//! DD-ST-022 failure injection and kill tests (CT-ST-063, CT-ST-007 style): an error or a kill
//! at any point of `apply_import` leaves the stored rows as they were before the import; the
//! verified pre-import copy is there or absent, never half written; the same import then runs.
//! Kill rounds per failpoint: `CHESS_STORE_KILL_ROUNDS` (default 100). Needs `test-support`.
#![cfg(feature = "test-support")]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "integration-test crate: clippy.toml allows these only inside #[test] functions, and the helpers here exist to abort a failing fixture"
)]

mod common;

use std::fs;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

use chess_domain::{Category, PlayerKind, Track, WallMs};
use chess_store::fault::{FaultPlan, KILL_MARKER};
use chess_store::{ImportPlan, Merge, PlayerImport, PlayerRecord, RatingRow, StoreError};
use common::{block_on, human, open_in, pid, raw};
use rusqlite::Connection;
use tempfile::TempDir;

const ENV_DIR: &str = "CHESS_STORE_IMPORT_KILL_DIR";
const ENV_PLAN: &str = "CHESS_STORE_IMPORT_KILL_PLAN";
const EIO: i32 = 5;

fn rounds() -> usize {
    std::env::var("CHESS_STORE_KILL_ROUNDS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(100)
}

/// Eve, new, with a consistent history.
fn plan() -> ImportPlan {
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

fn fixture(dir: &Path) {
    let store = open_in(dir).store;
    block_on(store.register_player(human(1, "Ann"))).unwrap();
    block_on(store.register_player(human(2, "Bob"))).unwrap();
    block_on(store.deregister_process()).unwrap();
}

fn rows(dir: &Path) -> Vec<String> {
    let c = raw(dir);
    let mut out = Vec::new();
    for sql in [
        "SELECT uuid || name || strict_elo FROM player ORDER BY id",
        "SELECT player_id || track || rating_after FROM rating_history ORDER BY id",
        "SELECT player_id || json FROM preferences ORDER BY player_id",
    ] {
        let mut st = c.prepare(sql).unwrap();
        out.extend(
            st.query_map([], |r| r.get::<_, String>(0))
                .unwrap()
                .map(Result::unwrap),
        );
    }
    out
}

fn copies(dir: &Path) -> Vec<std::path::PathBuf> {
    fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| {
            p.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("chess.db.pre-import-")
        })
        .collect()
}

fn assert_verified(copy: &Path) {
    let c = Connection::open(copy).unwrap();
    let check: String = c.query_row("PRAGMA quick_check", [], |r| r.get(0)).unwrap();
    assert_eq!(check, "ok");
    let eves: i64 = c
        .query_row("SELECT count(*) FROM player WHERE name = 'Eve'", [], |r| {
            r.get(0)
        })
        .unwrap();
    assert_eq!(eves, 0, "a pre-import copy is the state before the import");
}

/// With `name` failing, the import fails with `expected`, the rows are as before, and a
/// copy that exists is whole.
fn error_leaves_rows(name: &str, skip: u32, copy_expected: bool) -> StoreError {
    let dir = TempDir::new().unwrap();
    fixture(dir.path());
    let before = rows(dir.path());
    let store = open_in(dir.path()).store;
    let guard = FaultPlan::new()
        .errno(name, EIO)
        .skip(skip)
        .install(dir.path())
        .unwrap();
    let error = block_on(store.apply_import(plan())).unwrap_err();
    assert!(guard.fired(name) >= 1, "{name} never fired");
    drop(guard);
    assert_eq!(rows(dir.path()), before, "{name}: the rows changed");
    let found = copies(dir.path());
    assert_eq!(found.len(), usize::from(copy_expected), "{name}: {found:?}");
    for copy in &found {
        assert_verified(copy);
    }
    // The same import now succeeds.
    let outcome = block_on(store.apply_import(plan())).unwrap();
    assert_eq!(outcome.players_inserted, 1, "{name}");
    assert_eq!(copies(dir.path()).len(), usize::from(copy_expected) + 1);
    error
}

#[test]
fn an_error_before_the_commit_rolls_the_whole_import_back() {
    let error = error_leaves_rows("import.before_commit", 0, true);
    assert!(matches!(error, StoreError::Unavailable { .. }), "{error:?}");
}

#[test]
fn an_error_after_the_pre_import_copy_leaves_the_rows_and_a_whole_copy() {
    let error = error_leaves_rows("import.after_pre_import", 0, true);
    assert!(matches!(error, StoreError::Unavailable { .. }), "{error:?}");
}

#[test]
fn a_failed_pre_import_copy_stops_the_import_before_anything_is_written() {
    for name in [
        "sync.backup_copy_file",
        "sync.backup_copy_dir",
        "backup.verify",
    ] {
        let error = error_leaves_rows(name, 0, false);
        assert!(
            matches!(error, StoreError::BackupFailed { .. }),
            "{name}: {error:?}"
        );
    }
}

#[test]
fn the_import_failpoints_are_reached_by_the_real_import() {
    let dir = TempDir::new().unwrap();
    fixture(dir.path());
    let store = open_in(dir.path()).store;
    let guard = FaultPlan::new()
        .delay("import.after_pre_import", Duration::ZERO)
        .delay("import.before_commit", Duration::ZERO)
        .install(dir.path())
        .unwrap();
    block_on(store.apply_import(plan())).unwrap();
    assert_eq!(guard.fired("import.after_pre_import"), 1);
    assert_eq!(guard.fired("import.before_commit"), 1);
}

// ------------------------------------------------------------------------------- kills

/// The child: opens the store and runs the import with the parent's plan installed.
#[test]
fn import_kill_child_entry() {
    let Ok(dir) = std::env::var(ENV_DIR) else {
        return;
    };
    let faults = FaultPlan::parse(&std::env::var(ENV_PLAN).expect("plan")).expect("plan syntax");
    let _guard = faults.install(Path::new(&dir)).expect("registered names");
    let store = open_in(Path::new(&dir)).store;
    let result = block_on(store.apply_import(plan()));
    assert!(result.is_ok(), "the import ended with {result:?}");
}

fn run_child(dir: &Path, plan: &str) -> bool {
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "import_kill_child_entry",
            "--nocapture",
            "--test-threads=1",
        ])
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
            panic!("the child neither hit the failpoint nor finished in 60 s");
        }
    }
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

fn kill_rounds(failpoint: &str) {
    let template = TempDir::new().unwrap();
    fixture(template.path());
    let before = rows(template.path());
    for round in 0..rounds() {
        let dir = TempDir::new().unwrap();
        copy_dir(template.path(), dir.path());
        assert!(
            run_child(dir.path(), &format!("{failpoint}=kill")),
            "round {round}: {failpoint} never fired"
        );
        // The transaction never committed: the rows are the old ones, the copy is whole.
        let integrity: String = raw(dir.path())
            .query_row("PRAGMA integrity_check", [], |r| r.get(0))
            .unwrap();
        assert_eq!(integrity, "ok");
        assert_eq!(rows(dir.path()), before, "round {round}: {failpoint}");
        let found = copies(dir.path());
        assert_eq!(found.len(), 1, "round {round}: {found:?}");
        assert_verified(&found[0]);
        // The store opens and the same import runs to its end.
        let store = open_in(dir.path()).store;
        let outcome = block_on(store.apply_import(plan())).unwrap();
        assert_eq!(outcome.players_inserted, 1);
        assert_eq!(copies(dir.path()).len(), 2, "the retry writes its own copy");
        assert!(rows(dir.path()).iter().any(|r| r.contains("Eve")));
    }
}

#[test]
fn a_kill_at_import_after_pre_import_leaves_the_old_rows_and_a_whole_copy() {
    kill_rounds("import.after_pre_import");
}

#[test]
fn a_kill_at_import_before_commit_leaves_the_old_rows_and_a_whole_copy() {
    kill_rounds("import.before_commit");
}
