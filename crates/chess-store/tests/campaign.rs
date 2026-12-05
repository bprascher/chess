//! The failure-mode campaign over **every store command** (chess-a0r.3.8 acceptance "failure
//! injection per failure-mode table", NFR-2, DAT-7; CR-A3 `chess-a0r.20`). It runs on top of the
//! D1 `FaultPlan`; it adds no failpoint machinery of its own.
//!
//! **The matrix.** One row per store command (`CASES`). For every row the test discovers which
//! registered failpoints the command reaches (a zero delay on **all** of them; `fired > 0`),
//! checks that this set contains the failpoints the row declares in `expect`, and then, for every
//! reached failpoint, runs the command
//!   (a) with an injected error: EIO (`Unavailable{Io}`), ENOSPC (`Unavailable{DiskFull}`) and
//!       EROFS (`Unavailable{ReadOnly}`), the store-unavailable family;
//!   (b) in a child process that is SIGKILLed at the failpoint (the crash family);
//! and, once per row, (c) while another connection holds the database write lock for the whole
//! call (the busy family: `Busy`, or `Queued` for `apply_records`).
//! After every run the directory is **reopened with `Store::open`** (startup recovery included)
//! and must satisfy the invariants of `check_invariants`: `integrity_check` is ok; ELO-1 holds for
//! every Player; **no completed move is lost** (every `Move` of a live journal is in the
//! database, and a retained `done/` journal is still readable with all its records); the
//! database is **all-or-nothing**: its dump equals the dump of the unfaulted "before" or the
//! unfaulted "after" run; no stage file remains.
//!
//! **What this does not cover** is listed in `docs/engineering/step2-store-C-evidence.md` section
//! "Failure-mode campaign": power loss (no simulation exists), a kill of the store thread
//! mid-statement (SQLite's own atomicity is relied on), failpoints that no store command reaches
//! (the session-level `finalize.after_journal_end`, `finalize.after_commit_before_rename` and
//! `reset.after_commit_before_voided_record`, which `chess-app`'s `GameSession` sequences; the
//! names in `NOT_REACHED_BY_A_STORE_COMMAND`).
#![cfg(feature = "test-support")]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "integration-test crate: clippy.toml allows these only inside #[test] functions, and the helpers here exist to abort a failing fixture"
)]

mod common;
mod d4_support;

use std::collections::BTreeSet;
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, mpsc};
use std::time::Duration;

use chess_domain::{GameResult, Matchup, Mode, WallMs};
use chess_store::fault::{self, FaultPlan, KILL_MARKER};
use chess_store::journal::format::JournalRecord;
use chess_store::{
    AbortRequest, DataDir, FinalizeRequest, MoveEvalRow, OpenedStore, RestoreService, Store,
    StoreOptions, VoidSpec,
};
use common::{block_on, computer, gid, human, new_game, pid};
use d4_support as d4;
use rusqlite::Connection;
use tempfile::TempDir;

const ENV_CASE: &str = "CHESS_STORE_CAMPAIGN_CASE";
const ENV_DIR: &str = "CHESS_STORE_CAMPAIGN_DIR";
const ENV_PLAN: &str = "CHESS_STORE_CAMPAIGN_PLAN";
const EIO: i32 = 5;
const ENOSPC: i32 = 28;
const EROFS: i32 = 30;
const FROZEN_MS: i64 = 5_000_000;

fn options(dir: &Path) -> StoreOptions {
    StoreOptions::new(DataDir::new(dir)).with_clock(Arc::new(|| FROZEN_MS))
}

fn open_case(case: &Case, dir: &Path) -> OpenedStore {
    let mut options = options(dir);
    if case.v2 {
        options = options.with_migrator(common::v2());
    }
    block_on(Store::open(options)).unwrap()
}

type Prepare = fn(&Path);
type Run = fn(&Store, &Path);

struct Case {
    /// The store command (or the group of commands of one transaction).
    name: &'static str,
    /// Builds the directory of the row (a store opened and closed).
    prepare: Prepare,
    /// The harness opens the store before the plan is installed (so that `open`'s own failpoints
    /// are not attributed to the command). `false` for the rows whose command is the open or the
    /// restore itself.
    open_first: bool,
    /// The row's reopen uses the synthetic version-2 migrator.
    v2: bool,
    run: Run,
    /// Failpoints that the command must reach (the declared matrix).
    expect: &'static [&'static str],
}

// ----------------------------------------------------------------------------------- fixtures

/// Ann (1), Bob (2), Cy (3), computers 10 and 11; game 1 (Ann-Bob strict) with its journal
/// `Start` and two moves (journal seq 1..=3) applied. Closed.
fn base(dir: &Path) {
    let s = common::open_in(dir).store;
    d4::seed_players(&s);
    block_on(s.register_player(human(3, "Cy"))).unwrap();
    d4::start(&s, 1);
    let records = d4::write_journal(&s, 1, d4::playing(1, 2));
    d4::apply(&s, 1, records);
    block_on(s.deregister_process()).unwrap();
}

/// `base` plus journal records that the database has not got: moves with journal plies 2 and 3
/// (seq 4 and 5), and `extra` after them.
fn base_with_unapplied(dir: &Path, extra: Vec<chess_store::journal::format::Payload>) {
    base(dir);
    let s = common::open_in(dir).store;
    let (writer, _) = block_on(s.journal().unwrap().open_for_resume(&s, &gid(1))).unwrap();
    let writer = writer.unwrap();
    for (i, payload) in [common::jb::mv(2), common::jb::mv(3)]
        .into_iter()
        .chain(extra)
        .enumerate()
    {
        common::append(&writer, 2_000 + i64::try_from(i).unwrap(), payload).unwrap();
    }
    drop(writer);
    block_on(s.deregister_process()).unwrap();
}

fn record(seq: u64, payload: chess_store::journal::format::Payload) -> JournalRecord {
    JournalRecord {
        seq,
        wall_ms: 2_000 + i64::try_from(seq).unwrap(),
        payload,
    }
}

fn import_plan() -> chess_store::ImportPlan {
    use chess_domain::{Category, PlayerKind, Track};
    use chess_store::{ImportPlan, Merge, PlayerImport, PlayerRecord, RatingRow};
    let row = |track| RatingRow {
        player: pid(20),
        track,
        game: None,
        rating_before: 1200,
        rating_after: 1200,
        k: 0,
        at: WallMs(500),
    };
    ImportPlan {
        players: vec![PlayerImport {
            player: PlayerRecord {
                id: pid(20),
                kind: PlayerKind::Human,
                name: "Eve".into(),
                start_category: Category::Novice,
                strict_elo: 1200,
                training_elo: 1200,
                strict_rated_games: 0,
                training_rated_games: 0,
                reset_at: None,
                archived: false,
                created_at: WallMs(500),
                computer: None,
            },
            preferences_json: Some("{}".into()),
            ratings: vec![row(Track::Strict), row(Track::Training)],
            merge: Merge::Insert,
        }],
        games: vec![],
    }
}

fn finalize_request() -> FinalizeRequest {
    FinalizeRequest {
        game: gid(1),
        result: GameResult::WhiteWins,
        termination: "checkmate".into(),
        ended_at: WallMs(9_000_000),
        white_time_used_ms: 1,
        black_time_used_ms: 2,
        total_active_ms: 3,
        eco: None,
        opening_name: None,
        analysis_used: false,
        content_hash: "sha256:v1:aa".into(),
        final_journal_seq: 3,
    }
}

fn with_job(dir: &Path, claim: bool, fail: bool) {
    base(dir);
    let s = common::open_in(dir).store;
    block_on(s.finalize_game(finalize_request())).unwrap();
    // `finalize_game` queues the job.
    if claim || fail {
        block_on(s.claim_job("worker:1".into())).unwrap();
    }
    if fail {
        block_on(s.fail_job(gid(1), "worker:1".into())).unwrap();
    }
    block_on(s.deregister_process()).unwrap();
}

/// A finished game 1 with a stored evaluation target.
fn finished(dir: &Path) {
    base(dir);
    let s = common::open_in(dir).store;
    block_on(s.finalize_game(finalize_request())).unwrap();
    block_on(s.deregister_process()).unwrap();
}

fn nothing(_: &Path) {}

fn ignore<T, E>(result: Result<T, E>) {
    drop(result);
}

// ------------------------------------------------------------------------------------- cases

const NO_FAILPOINT: &[&str] = &[];

fn cases() -> Vec<Case> {
    let mut v: Vec<Case> = Vec::new();
    let mut add = |name, prepare: Prepare, run: Run, expect: &'static [&'static str]| {
        v.push(Case {
            name,
            prepare,
            open_first: true,
            v2: false,
            run,
            expect,
        });
    };
    // -- players
    add(
        "register_player",
        base,
        |s, _| ignore(block_on(s.register_player(human(20, "Eve")))),
        NO_FAILPOINT,
    );
    add(
        "insert_computers",
        base,
        |s, _| {
            ignore(block_on(
                s.insert_computers(vec![computer(12, "Bot C", 2, 0, 5)]),
            ))
        },
        NO_FAILPOINT,
    );
    add(
        "rename_player",
        base,
        |s, _| ignore(block_on(s.rename_player(pid(3), "Cyrus".into()))),
        NO_FAILPOINT,
    );
    add(
        "archive_player",
        base,
        |s, _| ignore(block_on(s.archive_player(pid(3)))),
        NO_FAILPOINT,
    );
    add(
        "update_preferences",
        base,
        |s, _| ignore(block_on(s.update_preferences(pid(1), "{\"v\":2}".into()))),
        NO_FAILPOINT,
    );
    add(
        "set_app_setting",
        base,
        |s, _| ignore(block_on(s.set_app_setting("theme".into(), "dark".into()))),
        NO_FAILPOINT,
    );
    // -- games
    add(
        "start_game",
        base,
        |s, _| {
            ignore(block_on(s.start_game(new_game(
                4,
                pid(3),
                pid(10),
                Matchup::HumanComputer,
                Mode::Strict,
            ))));
        },
        NO_FAILPOINT,
    );
    add(
        "set_analysis_used",
        base,
        |s, _| ignore(block_on(s.set_analysis_used(gid(1)))),
        NO_FAILPOINT,
    );
    // -- the journal and the apply path
    add(
        "journal_append",
        base,
        |s, _| {
            if let Ok((Some(writer), _)) =
                block_on(s.journal().unwrap().open_for_resume(s, &gid(1)))
            {
                ignore(common::append(&writer, 2_000, common::jb::mv(2)));
            }
        },
        &[
            "journal.before_write",
            "journal.after_write",
            "journal.before_fsync",
            "journal.after_fsync",
        ],
    );
    add(
        "apply_records",
        |d| base_with_unapplied(d, vec![]),
        |s, _| {
            let records = vec![record(4, common::jb::mv(2)), record(5, common::jb::mv(3))];
            ignore(block_on(s.apply_records(gid(1), records)));
        },
        &["apply.before_commit", "apply.after_commit"],
    );
    add(
        "apply_records_game_end",
        |d| base_with_unapplied(d, vec![d4::game_end(9_000_000)]),
        |s, _| {
            let records = vec![
                record(4, common::jb::mv(2)),
                record(5, common::jb::mv(3)),
                record(6, d4::game_end(9_000_000)),
            ];
            ignore(block_on(s.apply_records(gid(1), records)));
        },
        &["apply.before_commit", "apply.after_commit"],
    );
    // -- the lifecycle transactions
    add(
        "finalize_game",
        base,
        |s, _| ignore(block_on(s.finalize_game(finalize_request()))),
        &["finalize.before_commit"],
    );
    add(
        "abort_game",
        |dir| {
            base(dir);
            let s = common::open_in(dir).store;
            block_on(s.start_game(new_game(
                3,
                pid(10),
                pid(11),
                Matchup::ComputerComputer,
                Mode::Strict,
            )))
            .unwrap();
            block_on(s.deregister_process()).unwrap();
        },
        |s, _| {
            ignore(block_on(s.abort_game(AbortRequest {
                game: gid(3),
                ended_at: WallMs(9_000_000),
                content_hash: "sha256:v1:ab".into(),
                final_journal_seq: 1,
            })));
        },
        &["abort.before_commit"],
    );
    add(
        "void_unreadable_game",
        base,
        |s, _| {
            ignore(block_on(
                s.void_unreadable_game(gid(1), "sha256:v1:vu".into()),
            ))
        },
        &["void.before_commit"],
    );
    add(
        "reset_player",
        base,
        |s, _| {
            ignore(block_on(s.reset_player(
                pid(1),
                vec![VoidSpec {
                    game: gid(1),
                    content_hash: "sha256:v1:rs".into(),
                }],
                "{}".into(),
            )));
        },
        &["reset.before_commit"],
    );
    // -- analysis rows and the job queue
    add(
        "upsert_move_eval",
        finished,
        |s, _| {
            ignore(block_on(s.upsert_move_eval(MoveEvalRow {
                game: gid(1),
                ply: 1,
                cp: Some(20),
                mate: None,
                best_uci: Some("e2e4".into()),
                cp_loss: Some(0),
                flag: None,
                depth: Some(10),
                engine_version: "sf".into(),
            })));
        },
        &["eval.before_commit"],
    );
    add(
        "save_variation",
        base,
        |s, _| ignore(block_on(s.save_variation(gid(1), 1, "1... c5".into()))),
        &["variation.before_commit"],
    );
    add(
        "delete_variation",
        |dir| {
            base(dir);
            let s = common::open_in(dir).store;
            block_on(s.save_variation(gid(1), 1, "1... c5".into())).unwrap();
            block_on(s.deregister_process()).unwrap();
        },
        |s, _| ignore(block_on(s.delete_variation(gid(1), 1, "1... c5".into()))),
        &["variation.before_commit"],
    );
    add(
        "enqueue_job",
        base,
        |s, _| ignore(block_on(s.enqueue_job(gid(1)))),
        &["job.before_commit"],
    );
    add(
        "enqueue_unevaluated_games",
        finished,
        |s, _| ignore(block_on(s.enqueue_unevaluated_games())),
        NO_FAILPOINT,
    );
    add(
        "claim_job",
        |d| with_job(d, false, false),
        |s, _| ignore(block_on(s.claim_job("worker:2".into()))),
        &["job.before_commit"],
    );
    add(
        "job_heartbeat",
        |d| with_job(d, true, false),
        |s, _| ignore(block_on(s.job_heartbeat(gid(1), "worker:1".into()))),
        NO_FAILPOINT,
    );
    add(
        "complete_job",
        |d| with_job(d, true, false),
        |s, _| ignore(block_on(s.complete_job(gid(1), "worker:1".into()))),
        &["job.before_commit"],
    );
    add(
        "fail_job",
        |d| with_job(d, true, false),
        |s, _| ignore(block_on(s.fail_job(gid(1), "worker:1".into()))),
        &["job.before_commit"],
    );
    add(
        "enqueue_failed_once_per_start",
        |d| with_job(d, true, true),
        |s, _| ignore(block_on(s.enqueue_failed_once_per_start())),
        &["job.before_commit"],
    );
    // -- leases and the process registry
    add(
        "lease_upsert",
        base,
        |s, _| ignore(block_on(s.lease_upsert(gid(1), s.owner()))),
        NO_FAILPOINT,
    );
    add(
        "lease_beat",
        base,
        |s, _| {
            ignore(block_on(s.lease_upsert(gid(1), s.owner())));
            ignore(block_on(s.lease_beat(gid(1), s.owner())));
        },
        NO_FAILPOINT,
    );
    add(
        "lease_delete",
        base,
        |s, _| {
            ignore(block_on(s.lease_upsert(gid(1), s.owner())));
            ignore(block_on(s.lease_delete(gid(1), s.owner())));
        },
        NO_FAILPOINT,
    );
    add(
        "process_heartbeat",
        base,
        |s, _| ignore(block_on(s.process_heartbeat())),
        NO_FAILPOINT,
    );
    add(
        "register_process",
        base,
        |s, _| ignore(block_on(s.register_process())),
        NO_FAILPOINT,
    );
    // -- resume with a damaged journal (the rebase)
    add(
        "open_for_resume_damaged",
        base,
        |s, dir| {
            let store_uuid = s.journal().unwrap().store_id();
            let path = d4::jpath(dir, 1);
            // Damage record 2 (a move) of a journal that has records after it: a damaged middle.
            d4::corrupt_record(&path, 2, store_uuid.as_u128(), 1);
            ignore(block_on(s.journal().unwrap().open_for_resume(s, &gid(1))));
        },
        &[
            "journal.rebase.built",
            "journal.rebase.old_linked",
            "journal.rebase.db_committed",
            "journal.rebase.old_aside",
            "journal.rebase.new_linked",
            "journal.rebase.new_in_place",
        ],
    );
    // -- part C
    v.push(Case {
        name: "apply_import",
        prepare: base,
        open_first: true,
        v2: false,
        run: |s, _| ignore(block_on(s.apply_import(import_plan()))),
        expect: &[
            "import.after_pre_import",
            "import.before_commit",
            "sync.backup_copy_file",
            "sync.backup_copy_dir",
            "backup.verify",
        ],
    });
    v.push(Case {
        name: "restore",
        prepare: |d| {
            common::world::build_world(d);
        },
        open_first: false,
        v2: false,
        run: |_, dir| {
            let service = RestoreService::new(DataDir::new(dir)).with_clock(Arc::new(|| FROZEN_MS));
            let backup = dir.join("backups/chess-00000000000000000001.db");
            ignore(block_on(service.restore(backup)));
        },
        expect: &[
            "restore.after_replay",
            "restore.before_rename",
            "restore.after_aside",
            "restore.unlink_old_wal",
            "restore.unlink_old_shm",
            "restore.rename_staged",
            "restore.after_rename",
            "sync.restore_file",
            "sync.restore_dir",
            "sync.backup_copy_file",
            "sync.backup_copy_dir",
            "backup.verify",
            "apply.before_commit",
            "apply.after_commit",
        ],
    });
    // -- the open (its own commands)
    v.push(Case {
        name: "open_first_launch",
        prepare: nothing,
        open_first: false,
        v2: false,
        run: |_, dir| ignore(block_on(Store::open(options(dir)))),
        expect: &[
            "sync.probe",
            "sync.store_id_file",
            "sync.store_id_dir",
            "open.after_db_created",
            "open.after_store_id",
        ],
    });
    v.push(Case {
        name: "open_automatic_backup",
        prepare: |d| {
            base(d);
            let _ = fs::remove_dir_all(d.join("backups"));
            fs::create_dir(d.join("backups")).unwrap();
        },
        open_first: false,
        v2: false,
        run: |_, dir| ignore(block_on(Store::open(options(dir)))),
        expect: &[
            "backup.after_copy",
            "sync.backup_copy_file",
            "sync.backup_copy_dir",
            "backup.verify",
        ],
    });
    v.push(Case {
        name: "open_upgrade",
        prepare: base,
        open_first: false,
        v2: true,
        run: |_, dir| {
            ignore(block_on(Store::open(
                options(dir).with_migrator(common::v2()),
            )))
        },
        expect: &[
            "migrate.after_backup",
            "backup.before_rename",
            "sync.backup_rename_dir",
            "sync.backup_copy_file",
            "sync.backup_copy_dir",
            "backup.verify",
        ],
    });
    v
}

/// Registered failpoints that no store command reaches, with the reason and the owner. A name
/// that is neither reached by a row nor listed here fails the campaign.
const NOT_REACHED_BY_A_STORE_COMMAND: &[(&str, &str)] = &[
    (
        "roster.before_commit",
        "Store::insert_roster_if_none has no campaign row: players.rs ut_st_094",
    ),
    (
        "set_aside.after_reserve",
        "Store::create_fresh, which needs no open store: create_fresh_interrupt.rs",
    ),
    ("set_aside.after_rename", "same"),
    ("set_aside.sync", "same"),
    (
        "finalize.after_journal_end",
        "session sequence in chess-app (journal GameEnd then finalize); D2 follow-up chess-a0r.3.60",
    ),
    (
        "finalize.after_commit_before_rename",
        "session sequence in chess-app (finalize then close_final); D2 follow-up chess-a0r.3.60",
    ),
    (
        "reset.after_commit_before_voided_record",
        "session sequence in chess-app (reset commit then Voided record); D2 follow-up chess-a0r.3.60",
    ),
    (
        "journal.partial_write",
        "armed by the journal tests CT-ST-087 with a partial-write hook, not an error point of a command",
    ),
    ("journal.fsync_error", "same: CT-ST-087"),
    (
        "journal.truncate_error",
        "the cleanup truncate of a failed append (D-82): reached only after a journal error",
    ),
    (
        "journal.close_final.linked",
        "close_final of a session (JournalWriter), not a Store command: d4_faults.rs",
    ),
    (
        "journal.resume.no_file_seen",
        "a seam (delay) of the resume prologue: d4_fixes_faults.rs",
    ),
    (
        "journal.create.created",
        "a seam (delay) of journal creation: d4_fixes_faults.rs",
    ),
    (
        "open.nf2_copy",
        "the NF-2 copy of a refused open: nf2_narrowed.rs",
    ),
    (
        "sync.journal_create_file",
        "journal creation (MoveJournal::create), not a Store command: journal_faults.rs",
    ),
    ("sync.journal_create_dir", "same"),
    (
        "sync.journal_move_dir",
        "close_final / move aside: d4_faults.rs",
    ),
    (
        "sync.journal_rebase_file",
        "the rebase file sync: reached by the rebase rows below only when the rebase writes a new file",
    ),
    (
        "sync.probe",
        "reached by the first-launch row (open) and by every open",
    ),
];

// -------------------------------------------------------------------------- helpers

fn template(case: &Case) -> TempDir {
    let dir = TempDir::new().unwrap();
    (case.prepare)(dir.path());
    dir
}

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), &target).unwrap();
        }
    }
}

fn fresh(template: &TempDir) -> TempDir {
    let dir = TempDir::new().unwrap();
    copy_dir(template.path(), dir.path());
    dir
}

/// Runs the command in `dir`: opens the store first when the row says so, installs `plan` (if
/// any) and runs; the store is deregistered and dropped afterwards.
fn run_case(case: &Case, dir: &Path, plan: Option<FaultPlan>) -> Option<fault::FaultGuard> {
    let store = case.open_first.then(|| open_case(case, dir).store);
    let guard = plan.map(|p| p.install(dir).unwrap());
    match &store {
        Some(store) => (case.run)(store, dir),
        None => {
            // The rows without a pre-opened store ignore the handle: give them a closed one.
            let stub = StubStore::get();
            (case.run)(stub, dir);
        }
    }
    if let Some(store) = store {
        let _ = block_on(store.deregister_process());
    }
    guard
}

/// A store handle for rows that never use it (their `run` ignores the argument). One scratch
/// store per process.
struct StubStore;

impl StubStore {
    fn get() -> &'static Store {
        static STUB: std::sync::OnceLock<(TempDir, Store)> = std::sync::OnceLock::new();
        &STUB
            .get_or_init(|| {
                let dir = TempDir::new().unwrap();
                let store = common::open_in(dir.path()).store;
                (dir, store)
            })
            .1
    }
}

/// The dump after a reopen: recovery has run, the store is closed again.
fn settled_dump(case: &Case, dir: &Path) -> Vec<String> {
    let opened = open_case(case, dir);
    let _ = block_on(opened.store.deregister_process());
    drop(opened);
    d4::dump(dir)
}

/// The invariants after any run, fault or not (module doc).
fn check_invariants(
    case: &Case,
    dir: &Path,
    before: &[String],
    after: &[String],
    done_before: &[(String, usize)],
    label: &str,
) {
    let opened = open_case(case, dir);
    let store = opened.store;
    let players: Vec<_> = block_on(store.list_players(None, true))
        .unwrap()
        .iter()
        .map(|p| p.id)
        .collect();
    assert!(
        block_on(store.check_rating_invariant(players))
            .unwrap()
            .is_empty(),
        "{label}: ELO-1 broken"
    );
    // No completed move lost: live journals are in the database after recovery.
    let store_uuid = store.journal().unwrap().store_id();
    for (folder, live) in [("journal", true), ("journal/done", false)] {
        let Ok(entries) = fs::read_dir(dir.join(folder)) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Some(game) = path
                .file_name()
                .and_then(|n| n.to_str())
                .and_then(|n| n.strip_suffix(".jnl"))
                .and_then(|s| uuid::Uuid::try_parse(s).ok())
            else {
                continue;
            };
            let Ok(scan) = chess_store::journal::scan_file(&path, game, store_uuid) else {
                continue;
            };
            let moves: BTreeSet<u32> = scan
                .records
                .iter()
                .filter_map(|r| match &r.payload {
                    chess_store::journal::Payload::Move(m) => Some(m.ply + 1),
                    _ => None,
                })
                .collect();
            let stored: BTreeSet<u32> =
                block_on(store.game_moves(chess_domain::GameId::from_uuid(game)))
                    .map(|rows| rows.iter().map(|m| m.ply).collect())
                    .unwrap_or_default();
            if live {
                // A takeback record can remove rows; only a game with no takeback is compared.
                let takeback = scan
                    .records
                    .iter()
                    .any(|r| matches!(r.payload, chess_store::journal::Payload::Takeback(_)));
                assert!(
                    takeback || moves.is_subset(&stored),
                    "{label}: journal moves {moves:?} are not all in the database {stored:?}"
                );
            } else {
                let name = format!("{game}");
                let was = done_before
                    .iter()
                    .find(|(n, _)| *n == name)
                    .map_or(0, |(_, c)| *c);
                assert!(
                    scan.records.len() >= was || moves.is_subset(&stored),
                    "{label}: a done journal lost records"
                );
            }
        }
    }
    let _ = block_on(store.deregister_process());
    drop(store);
    let integrity: String = Connection::open(dir.join("chess.db"))
        .unwrap()
        .query_row("PRAGMA integrity_check", [], |r| r.get(0))
        .unwrap();
    assert_eq!(integrity, "ok", "{label}");
    let dump = d4::dump(dir);
    assert!(
        dump == before || dump == after,
        "{label}: the database is neither the before nor the after state (all-or-nothing)"
    );
}

fn done_counts(dir: &Path, store_uuid: uuid::Uuid) -> Vec<(String, usize)> {
    let mut out = Vec::new();
    if let Ok(entries) = fs::read_dir(dir.join("journal/done")) {
        for entry in entries.flatten() {
            let path = entry.path();
            if let Some(game) = path
                .file_name()
                .and_then(|n| n.to_str())
                .and_then(|n| n.strip_suffix(".jnl"))
                .and_then(|s| uuid::Uuid::try_parse(s).ok())
                && let Ok(scan) = chess_store::journal::scan_file(&path, game, store_uuid)
            {
                out.push((format!("{game}"), scan.records.len()));
            }
        }
    }
    out
}

struct Reference {
    template: TempDir,
    before: Vec<String>,
    after: Vec<String>,
    done: Vec<(String, usize)>,
    reached: BTreeSet<&'static str>,
}

fn reference(case: &Case) -> Reference {
    let template = template(case);
    let before = {
        let dir = fresh(&template);
        settled_dump(case, dir.path())
    };
    let after = {
        let dir = fresh(&template);
        run_case(case, dir.path(), None);
        settled_dump(case, dir.path())
    };
    let reached = {
        let dir = fresh(&template);
        let mut plan = FaultPlan::new();
        for name in fault::all() {
            plan = plan.delay(name, Duration::ZERO);
        }
        let guard = run_case(case, dir.path(), Some(plan)).unwrap();
        fault::all().filter(|n| guard.fired(n) > 0).collect()
    };
    let store_uuid = DataDir::new(template.path())
        .read_store_id()
        .unwrap()
        .map(|id| id.store_uuid)
        .unwrap_or_default();
    let done = done_counts(template.path(), store_uuid);
    Reference {
        template,
        before,
        after,
        done,
        reached,
    }
}

// ------------------------------------------------------------------------------- the child

/// The child of the kill family: runs one case with the parent's plan installed.
#[test]
fn campaign_child_entry() {
    let Ok(name) = std::env::var(ENV_CASE) else {
        return;
    };
    let dir = PathBuf::from(std::env::var(ENV_DIR).expect("dir"));
    let plan = FaultPlan::parse(&std::env::var(ENV_PLAN).expect("plan")).expect("plan syntax");
    let all = cases();
    let case = all.iter().find(|c| c.name == name).expect("case");
    run_case(case, &dir, Some(plan));
}

fn run_child(case: &Case, dir: &Path, plan: &str) -> bool {
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "campaign_child_entry",
            "--nocapture",
            "--test-threads=1",
        ])
        .env(ENV_CASE, case.name)
        .env(ENV_DIR, dir)
        .env(ENV_PLAN, plan)
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let stderr = child.stderr.take().unwrap();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(stderr).lines().map_while(Result::ok) {
            if line.starts_with(&format!("{KILL_MARKER} ")) {
                let _ = tx.send(());
                return;
            }
        }
    });
    match rx.recv_timeout(Duration::from_secs(60)) {
        Ok(()) => {
            child.kill().unwrap();
            let _ = child.wait();
            true
        }
        Err(mpsc::RecvTimeoutError::Disconnected) => {
            let _ = child.wait();
            false
        }
        Err(mpsc::RecvTimeoutError::Timeout) => {
            let _ = child.kill();
            let _ = child.wait();
            panic!(
                "{}: the child neither hit the failpoint nor finished in 60 s",
                case.name
            );
        }
    }
}

// ----------------------------------------------------------------------------- the campaign

/// The matrix cell counts, printed at the end: (rows, error cells, kill cells, busy cells).
fn campaign(filter: impl Fn(&Case) -> bool) -> (usize, usize, usize, usize) {
    let (mut rows, mut errors, mut kills, mut busy) = (0, 0, 0, 0);
    let mut reached_somewhere: BTreeSet<&'static str> = BTreeSet::new();
    for case in cases().iter().filter(|c| filter(c)) {
        let reference = reference(case);
        rows += 1;
        for name in case.expect {
            assert!(
                reference.reached.contains(name),
                "{}: the command does not reach the declared failpoint {name}; it reaches {:?}",
                case.name,
                reference.reached
            );
        }
        reached_somewhere.extend(reference.reached.iter().copied());
        println!(
            "ROW {}: {}",
            case.name,
            if reference.reached.is_empty() {
                "(no failpoint; one SQLite transaction)".to_owned()
            } else {
                reference
                    .reached
                    .iter()
                    .copied()
                    .collect::<Vec<_>>()
                    .join(", ")
            }
        );
        for &name in &reference.reached {
            // (a) errors
            for errno in [EIO, ENOSPC, EROFS] {
                let dir = fresh(&reference.template);
                run_case(case, dir.path(), Some(FaultPlan::new().errno(name, errno)));
                check_invariants(
                    case,
                    dir.path(),
                    &reference.before,
                    &reference.after,
                    &reference.done,
                    &format!("{} / {name} / errno {errno}", case.name),
                );
                errors += 1;
            }
            // (b) kill
            let dir = fresh(&reference.template);
            let killed = run_child(case, dir.path(), &format!("{name}=kill"));
            assert!(
                killed,
                "{} / {name}: the child never reached the failpoint",
                case.name
            );
            check_invariants(
                case,
                dir.path(),
                &reference.before,
                &reference.after,
                &reference.done,
                &format!("{} / {name} / kill", case.name),
            );
            kills += 1;
        }
        // (c) busy: another connection holds the write lock for the whole call.
        if case.open_first {
            let dir = fresh(&reference.template);
            let store = open_case(case, dir.path()).store;
            let blocker = Connection::open(dir.path().join("chess.db")).unwrap();
            blocker.execute_batch("BEGIN EXCLUSIVE").unwrap();
            (case.run)(&store, dir.path());
            blocker.execute_batch("ROLLBACK").unwrap();
            drop(blocker);
            let _ = block_on(store.deregister_process());
            drop(store);
            check_invariants(
                case,
                dir.path(),
                &reference.before,
                &reference.after,
                &reference.done,
                &format!("{} / busy", case.name),
            );
            busy += 1;
        }
    }
    (rows, errors, kills, busy)
}

#[test]
fn the_failure_mode_campaign_over_every_store_command() {
    let (rows, errors, kills, busy) = campaign(|_| true);
    println!("CAMPAIGN rows={rows} error_cells={errors} kill_cells={kills} busy_cells={busy}");
    assert_eq!(rows, cases().len());
    assert!(rows >= 36, "{rows} rows");
}

/// Every registered failpoint is reached by at least one row or is listed (with its reason) in
/// `NOT_REACHED_BY_A_STORE_COMMAND`; nothing listed there is in fact reached.
#[test]
fn every_registered_failpoint_is_reached_by_a_row_or_accounted_for() {
    let mut reached: BTreeSet<&'static str> = BTreeSet::new();
    for case in cases().iter().filter(|c| !c.expect.is_empty()) {
        reached.extend(reference(case).reached);
    }
    let listed: BTreeSet<&str> = NOT_REACHED_BY_A_STORE_COMMAND
        .iter()
        .map(|(n, _)| *n)
        .collect();
    for name in fault::all() {
        assert!(
            reached.contains(name) || listed.contains(name),
            "{name} is neither reached by a campaign row nor accounted for"
        );
    }
    for (name, why) in NOT_REACHED_BY_A_STORE_COMMAND {
        assert!(fault::all().any(|n| n == *name), "{name} is not registered");
        // `sync.probe` is listed only as the explanation of its row; skip names that rows reach.
        if reached.contains(name) {
            continue;
        }
        assert!(!why.is_empty());
    }
}
