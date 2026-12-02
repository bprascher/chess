//! DD-ST-021 `RestoreService` (SDD 3.9.3, 3.11.10): CT-ST-050..053, CT-ST-081, CT-ST-086,
//! UT-ST-089 (restore half), plus the swap discipline (no replace, old database kept) and the
//! errors that leave `chess.db` untouched. Failure injection through `FaultPlan` is in the
//! second half of the file and needs the `test-support` feature.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "integration-test crate: clippy.toml allows these only inside #[test] functions, and the helpers here exist to abort a failing fixture"
)]

mod common;

use std::fs;
use std::path::Path;
use std::sync::Arc;

use chess_domain::{Matchup, Mode};
use chess_store::journal::format::JournalRecord;
use chess_store::{DataDir, RestoreReport, RestoreService, StoreError, UnrestoredReason};
use common::world::{self, build_world, done_file, journal_file, unrestored_file, untouched};
use common::{block_on, gid, human, new_game, open_in, pid, raw};
use rusqlite::Connection;
use tempfile::TempDir;

const CLOCK_MS: i64 = 1_700_000_000_000;

fn service(dir: &Path) -> RestoreService {
    RestoreService::new(DataDir::new(dir))
        .with_process("cli", "test")
        .with_clock(Arc::new(|| CLOCK_MS))
}

fn restore(dir: &Path, backup: &Path) -> Result<RestoreReport, StoreError> {
    block_on(service(dir).restore(backup.to_path_buf()))
}

fn scalar(dir: &Path, sql: &str) -> i64 {
    raw(dir).query_row(sql, [], |r| r.get(0)).unwrap()
}

fn text(dir: &Path, sql: &str) -> String {
    raw(dir).query_row(sql, [], |r| r.get(0)).unwrap()
}

fn game_uuid(n: u128) -> String {
    uuid::Uuid::from_u128(n).hyphenated().to_string()
}

fn moves_of(dir: &Path, game: u128) -> i64 {
    raw(dir)
        .query_row(
            "SELECT count(*) FROM move WHERE game_id = (SELECT id FROM game WHERE uuid = ?1)",
            [game_uuid(game)],
            |r| r.get(0),
        )
        .unwrap()
}

fn status_of(dir: &Path, game: u128) -> String {
    raw(dir)
        .query_row(
            "SELECT status FROM game WHERE uuid = ?1",
            [game_uuid(game)],
            |r| r.get(0),
        )
        .unwrap()
}

fn elo_of(dir: &Path, player: u128) -> i64 {
    raw(dir)
        .query_row(
            "SELECT strict_elo FROM player WHERE uuid = ?1",
            [game_uuid(player)],
            |r| r.get(0),
        )
        .unwrap()
}

fn names(dir: &Path) -> Vec<String> {
    let mut out: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    out.sort();
    out
}

/// Every table that a restore can change, as text rows in a stable order.
fn dump(dir: &Path) -> Vec<Vec<Vec<String>>> {
    let c = raw(dir);
    let mut out = Vec::new();
    for sql in [
        "SELECT uuid, status, journal_seq, result, white_elo_after, black_elo_after, ended_at FROM game ORDER BY uuid",
        "SELECT game_id, ply, uci FROM move ORDER BY game_id, ply",
        "SELECT uuid, strict_elo, strict_rated_games FROM player ORDER BY uuid",
        "SELECT player_id, track, game_id, rating_before, rating_after FROM rating_history ORDER BY id",
        "SELECT player_id, mode, game_id FROM unfinished_slot ORDER BY player_id",
    ] {
        let mut st = c.prepare(sql).unwrap();
        let n = st.column_count();
        let rows: Vec<Vec<String>> = st
            .query_map([], |r| {
                (0..n)
                    .map(|i| {
                        r.get::<_, rusqlite::types::Value>(i)
                            .map(|v| format!("{v:?}"))
                    })
                    .collect()
            })
            .unwrap()
            .map(Result::unwrap)
            .collect();
        out.push(rows);
    }
    out
}

// ------------------------------------------------------------------- CT-ST-050

/// CT-ST-050: a game that finished after the backup is applied once, from `done/`; a game in
/// progress gets its later moves from its live journal. The report names them.
#[test]
fn ct_st_050_the_journals_bring_the_backup_up_to_date() {
    let dir = TempDir::new().unwrap();
    let backup = build_world(dir.path());
    assert_eq!(moves_of(dir.path(), 50), 1, "the database is behind");
    let report = restore(dir.path(), &backup).unwrap();

    assert_eq!(moves_of(dir.path(), 50), 3);
    assert_eq!(status_of(dir.path(), 50), "in_progress");
    assert_eq!(moves_of(dir.path(), 51), 2);
    assert_eq!(status_of(dir.path(), 51), "completed");
    assert_eq!(
        text(
            dir.path(),
            "SELECT result FROM game WHERE uuid = '00000000-0000-0000-0000-000000000033'"
        ),
        "1-0"
    );
    assert_eq!(
        report.moves_recovered, 3,
        "two for game 50, one for game 51"
    );
    assert_eq!(report.games_replayed, vec![gid(50), gid(51)]);
    assert_eq!(report.games_finalised, vec![gid(51)]);
    assert!(report.games_created.is_empty() && report.unrestored.is_empty());
    // The finalize ran once: the winner gained, the loser lost, one history row each.
    assert!(elo_of(dir.path(), 3) > 1200);
    assert!(elo_of(dir.path(), 4) < 1200);
    assert_eq!(
        scalar(
            dir.path(),
            "SELECT count(*) FROM rating_history WHERE game_id IS NOT NULL"
        ),
        2
    );
    // The restored game is open again: its slots are back (placed after the finalize, R-ST-7).
    assert_eq!(
        scalar(dir.path(), "SELECT count(*) FROM unfinished_slot"),
        2
    );
    assert_eq!(
        text(
            dir.path(),
            "SELECT g.uuid FROM unfinished_slot s JOIN game g ON g.id = s.game_id LIMIT 1"
        ),
        game_uuid(50)
    );
    // The store opens and agrees.
    let opened = open_in(dir.path());
    assert_eq!(block_on(opened.store.game_moves(gid(50))).unwrap().len(), 3);
    assert!(
        block_on(
            opened
                .store
                .check_rating_invariant(vec![pid(1), pid(2), pid(3), pid(4)])
        )
        .unwrap()
        .is_empty()
    );
}

/// CT-ST-050 (idempotence): restoring from a backup taken **after** a restore gives the same
/// rows. Game 51 is final with the same `journal_seq` in that backup, so nothing is replayed
/// for it (it is skipped, not finalised twice).
#[test]
fn ct_st_050_a_second_restore_changes_nothing_that_counts() {
    let dir = TempDir::new().unwrap();
    let backup = build_world(dir.path());
    restore(dir.path(), &backup).unwrap();
    let first = dump(dir.path());
    let newer = world::take_backup(dir.path(), "chess-00000000000000000002.db");
    let report = restore(dir.path(), &newer).unwrap();
    assert_eq!(dump(dir.path()), first);
    assert_eq!(report.games_skipped, vec![gid(51)]);
    assert!(report.games_finalised.is_empty());
    assert_eq!(report.moves_recovered, 0);
    // And from the old backup again: the journals are applied once more, to the same result.
    restore(dir.path(), &backup).unwrap();
    assert_eq!(dump(dir.path()), first);
}

/// UT-ST-089 (restore half): a `Start`-only journal of a game the backup lacks creates the
/// row with `started_at` equal to the record's `wall_ms`.
#[test]
fn ut_st_089_a_start_only_journal_creates_the_game_with_the_records_wall_time() {
    let dir = TempDir::new().unwrap();
    let backup = build_world(dir.path());
    // Game 52 (players 3 and 4: free after game 51 ends) exists only as a journal.
    let store = open_in(dir.path()).store;
    let writer = store.journal().unwrap().create(&gid(52)).unwrap();
    world::append(&writer, 77_777, world::start(52, 3, 4));
    drop(writer);
    block_on(store.deregister_process()).unwrap();
    drop(store);
    let report = restore(dir.path(), &backup).unwrap();
    assert_eq!(report.games_created, vec![gid(52)]);
    assert_eq!(
        scalar(
            dir.path(),
            "SELECT started_at FROM game WHERE uuid = '00000000-0000-0000-0000-000000000034'"
        ),
        77_777
    );
    assert_eq!(status_of(dir.path(), 52), "in_progress");
    // Game 51 ended, so players 3 and 4 hold a slot for game 52 only.
    assert_eq!(
        scalar(dir.path(), "SELECT count(*) FROM unfinished_slot"),
        4
    );
}

/// Builds two games against one computer; the game with the SMALLER uuid ends LATER. Returns
/// the backup (taken before either ended).
fn two_games_one_computer(dir: &Path) -> std::path::PathBuf {
    let store = open_in(dir).store;
    block_on(store.register_player(human(1, "Ann"))).unwrap();
    // Bob is rated far above Ann, so the computer's two losses depend on their order.
    let mut bob = human(2, "Bob");
    bob.strict_elo = 1800;
    block_on(store.register_player(bob)).unwrap();
    block_on(store.insert_computers(vec![common::computer(10, "Bot", 1, 0, 3)])).unwrap();
    for (game, human_id) in [(70u128, 1u128), (71, 2)] {
        block_on(store.start_game(new_game(
            game,
            pid(human_id),
            pid(10),
            Matchup::HumanComputer,
            Mode::Strict,
        )))
        .unwrap();
    }
    let journal = store.journal().unwrap();
    let writers: Vec<_> = [70u128, 71]
        .iter()
        .map(|g| journal.create(&gid(*g)).unwrap())
        .collect();
    for (writer, game, human_id) in [(&writers[0], 70u128, 1u128), (&writers[1], 71, 2)] {
        let records = vec![world::append(
            writer,
            10_000,
            world::start_hc(game, human_id, 10),
        )];
        block_on(store.apply_records(gid(game), records)).unwrap();
    }
    let backup = world::take_backup(dir, "chess-00000000000000000001.db");
    world::append(&writers[1], 10_001, world::end(8_000_000));
    world::append(&writers[0], 10_001, world::end(9_000_000));
    for w in writers {
        w.close_final().unwrap();
    }
    block_on(store.deregister_process()).unwrap();
    drop(store);
    backup
}

/// The computer's rating before and after each game (the part of the result that depends on the
/// order of the finalizes), and its final rating.
fn computer_trail(dir: &Path) -> (Vec<(String, i64, i64)>, i64) {
    let c = raw(dir);
    let mut st = c
        .prepare("SELECT uuid, black_elo_before, black_elo_after FROM game ORDER BY uuid")
        .unwrap();
    let rows = st
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    (rows, elo_of(dir, 10))
}

/// The computer's trail after the two finalizes, applied live in the given order.
fn live_computer_trail(order: [(u128, i64); 2]) -> (Vec<(String, i64, i64)>, i64) {
    let dir = TempDir::new().unwrap();
    two_games_one_computer(dir.path());
    let store = open_in(dir.path()).store;
    for (game, ended) in order {
        block_on(store.apply_records(
            gid(game),
            vec![JournalRecord {
                seq: 2,
                wall_ms: 10_001,
                payload: world::end(ended),
            }],
        ))
        .unwrap();
    }
    block_on(store.deregister_process()).unwrap();
    drop(store);
    computer_trail(dir.path())
}

/// D-72 (CT-ST-050): the games that ended after the backup are finalised in ascending
/// `ended_at`, not in uuid order. Two games against one computer make the order visible in the
/// computer's rating.
#[test]
fn ct_st_050_finalises_in_end_order_not_uuid_order() {
    let in_end_order = live_computer_trail([(71, 8_000_000), (70, 9_000_000)]);
    let in_uuid_order = live_computer_trail([(70, 9_000_000), (71, 8_000_000)]);
    assert_ne!(
        in_end_order, in_uuid_order,
        "the fixture must make the order matter"
    );

    let dir = TempDir::new().unwrap();
    let backup = two_games_one_computer(dir.path());
    let report = restore(dir.path(), &backup).unwrap();
    assert_eq!(report.games_finalised, vec![gid(71), gid(70)]);
    assert_eq!(computer_trail(dir.path()), in_end_order);
}

// ------------------------------------------------------------------- CT-ST-051 (R-19)

/// Registers player 9 and writes a `Start` journal of game `game` for players 1 (or `white`)
/// and 9, after the backup; returns nothing (the store is closed).
fn late_player_journal(dir: &Path, game: u128, white: u128) {
    let store = open_in(dir).store;
    block_on(store.register_player(human(9, "Late"))).unwrap();
    let writer = store.journal().unwrap().create(&gid(game)).unwrap();
    world::append(&writer, 20_000, world::start(game, white, 9));
    drop(writer);
    block_on(store.deregister_process()).unwrap();
    drop(store);
}

/// CT-ST-051: a game whose Player was created after the backup cannot be restored: its journal
/// moves to `journal/unrestored/` byte for byte, the report names it, and no row is invented.
#[test]
fn ct_st_051_a_player_created_after_the_backup_sends_the_journal_to_unrestored() {
    let dir = TempDir::new().unwrap();
    let backup = build_world(dir.path());
    late_player_journal(dir.path(), 60, 3);
    let original = fs::read(journal_file(dir.path(), 60)).unwrap();

    let report = restore(dir.path(), &backup).unwrap();
    assert_eq!(report.unrestored.len(), 1);
    let entry = &report.unrestored[0];
    assert_eq!(
        (entry.game, entry.reason),
        (gid(60), UnrestoredReason::PlayerMissing)
    );
    assert_eq!(
        entry.moved_to.as_deref(),
        Some(unrestored_file(dir.path(), 60).as_path())
    );
    assert_eq!(fs::read(unrestored_file(dir.path(), 60)).unwrap(), original);
    assert!(!journal_file(dir.path(), 60).exists());
    assert_eq!(
        scalar(
            dir.path(),
            "SELECT count(*) FROM game WHERE uuid = '00000000-0000-0000-0000-00000000003c'"
        ),
        0
    );
    assert_eq!(moves_of(dir.path(), 50), 3, "the other games were restored");
}

/// CT-ST-051: a name that is already in `unrestored/` is never replaced.
#[test]
fn ct_st_051_unrestored_never_replaces_an_earlier_file() {
    let dir = TempDir::new().unwrap();
    let backup = build_world(dir.path());
    late_player_journal(dir.path(), 60, 3);
    fs::create_dir_all(dir.path().join("journal/unrestored")).unwrap();
    fs::write(unrestored_file(dir.path(), 60), b"earlier").unwrap();
    let report = restore(dir.path(), &backup).unwrap();
    assert_eq!(
        fs::read(unrestored_file(dir.path(), 60)).unwrap(),
        b"earlier"
    );
    let moved = report.unrestored[0].moved_to.clone().unwrap();
    assert!(moved.to_string_lossy().ends_with(".1.jnl"), "{moved:?}");
}

/// A journal that cannot be read, and one of another store, are unrestored with their reasons.
#[test]
fn unreadable_and_foreign_journals_go_to_unrestored_with_their_reasons() {
    let dir = TempDir::new().unwrap();
    let backup = build_world(dir.path());
    fs::write(journal_file(dir.path(), 61), b"not a journal at all").unwrap();
    let other = TempDir::new().unwrap();
    let foreign = {
        let store = open_in(other.path()).store;
        block_on(store.register_player(human(1, "Ann"))).unwrap();
        block_on(store.register_player(human(2, "Bob"))).unwrap();
        let w = store.journal().unwrap().create(&gid(62)).unwrap();
        world::append(&w, 20_000, world::start(62, 1, 2));
        drop(w);
        block_on(store.deregister_process()).unwrap();
        drop(store);
        fs::read(journal_file(other.path(), 62)).unwrap()
    };
    fs::write(journal_file(dir.path(), 62), foreign).unwrap();
    let report = restore(dir.path(), &backup).unwrap();
    let reason = |g| {
        report
            .unrestored
            .iter()
            .find(|u| u.game == gid(g))
            .map(|u| u.reason)
    };
    assert_eq!(reason(61), Some(UnrestoredReason::Unreadable));
    assert_eq!(reason(62), Some(UnrestoredReason::ForeignStore));
    assert!(unrestored_file(dir.path(), 61).exists() && unrestored_file(dir.path(), 62).exists());
}

/// 3.11.10 step 3: a game that restore creates and whose slot another game holds is not
/// restored; the holder is untouched.
#[test]
fn a_created_game_whose_slot_is_taken_goes_to_unrestored() {
    let dir = TempDir::new().unwrap();
    let backup = build_world(dir.path());
    // Game 63 for players 1 and 2 in strict mode: game 50 (in the backup) holds both slots.
    let store = open_in(dir.path()).store;
    let w = store.journal().unwrap().create(&gid(63)).unwrap();
    world::append(&w, 20_000, world::start(63, 1, 2));
    drop(w);
    block_on(store.deregister_process()).unwrap();
    drop(store);
    let report = restore(dir.path(), &backup).unwrap();
    assert_eq!(report.unrestored.len(), 1);
    assert_eq!(report.unrestored[0].reason, UnrestoredReason::SlotTaken);
    assert!(report.games_created.is_empty());
    assert_eq!(
        scalar(
            dir.path(),
            "SELECT count(*) FROM game WHERE uuid = '00000000-0000-0000-0000-00000000003f'"
        ),
        0,
        "no row without a slot is left behind"
    );
    assert_eq!(
        scalar(dir.path(), "SELECT count(*) FROM unfinished_slot"),
        2
    );
    assert!(unrestored_file(dir.path(), 63).exists());
}

/// CT-ST-086: a reset-voided journal replays the void over a backup taken before the reset;
/// the copy gets the record's `ended_at` and `content_hash`, the slots are gone and a job is
/// queued.
#[test]
fn ct_st_086_a_voided_journal_replays_the_void_from_the_record() {
    let dir = TempDir::new().unwrap();
    let backup = build_world(dir.path());
    {
        let store = open_in(dir.path()).store;
        let journal = store.journal().unwrap();
        let (writer, _) = block_on(journal.open_for_resume(&store, &gid(50))).unwrap();
        let writer = writer.unwrap();
        world::append(&writer, 30_000, world::voided(8_500_000, Some(1)));
        writer.close_final().unwrap();
        block_on(store.deregister_process()).unwrap();
    }
    assert!(!journal_file(dir.path(), 50).exists() && done_file(dir.path(), 50).exists());
    let report = restore(dir.path(), &backup).unwrap();
    assert!(report.games_finalised.contains(&gid(50)));
    assert_eq!(status_of(dir.path(), 50), "voided");
    assert_eq!(
        scalar(
            dir.path(),
            "SELECT ended_at FROM game WHERE uuid = '00000000-0000-0000-0000-000000000032'"
        ),
        8_500_000
    );
    assert_eq!(
        text(
            dir.path(),
            "SELECT content_hash FROM game WHERE uuid = '00000000-0000-0000-0000-000000000032'"
        ),
        "sha256:v1:void"
    );
    assert_eq!(
        scalar(
            dir.path(),
            "SELECT count(*) FROM unfinished_slot WHERE game_id = (SELECT id FROM game WHERE uuid = '00000000-0000-0000-0000-000000000032')"
        ),
        0
    );
    assert_eq!(
        scalar(
            dir.path(),
            "SELECT count(*) FROM analysis_job WHERE state = 'queued'"
        ),
        2,
        "the void and the finalize of game 51 each queue a job"
    );
}

// ------------------------------------------------------------------- the swap

/// The old database is kept, never replaced: `chess.db.pre-restore-<ms>` holds the old content;
/// a second restore at the same time takes the next name and leaves the first untouched.
#[test]
fn the_old_database_is_kept_aside_and_a_name_is_never_replaced() {
    let dir = TempDir::new().unwrap();
    let backup = build_world(dir.path());
    let old_moves = moves_of(dir.path(), 50);
    let first = restore(dir.path(), &backup).unwrap();
    let aside = first.aside.clone().unwrap();
    assert_eq!(
        aside,
        dir.path().join(format!("chess.db.pre-restore-{CLOCK_MS}"))
    );
    let kept = Connection::open(&aside).unwrap();
    let kept_moves: i64 = kept
        .query_row(
            "SELECT count(*) FROM move WHERE game_id = (SELECT id FROM game WHERE uuid = ?1)",
            [game_uuid(50)],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(kept_moves, old_moves, "the aside file is the old database");
    drop(kept);
    let aside_bytes = fs::read(&aside).unwrap();

    let second = restore(dir.path(), &backup).unwrap();
    assert_eq!(
        second.aside.unwrap(),
        dir.path()
            .join(format!("chess.db.pre-restore-{CLOCK_MS}.1"))
    );
    assert_eq!(
        fs::read(&aside).unwrap(),
        aside_bytes,
        "the first aside copy is untouched"
    );
    let left = names(dir.path());
    assert!(
        !left.iter().any(|n| n.starts_with("chess.db.restoring")),
        "{left:?}"
    );
}

/// The restored database carries no process or lease rows of the backup's moment (ASM-C-3),
/// and the store opens on it.
#[test]
fn the_restored_database_has_no_liveness_rows_and_opens_as_a_store() {
    let dir = TempDir::new().unwrap();
    let backup = build_world(dir.path());
    let c = Connection::open(&backup).unwrap();
    let rows: i64 = c
        .query_row("SELECT count(*) FROM process_heartbeat", [], |r| r.get(0))
        .unwrap();
    assert!(rows >= 1, "the fixture backup carries a process row");
    drop(c);
    restore(dir.path(), &backup).unwrap();
    assert_eq!(
        scalar(dir.path(), "SELECT count(*) FROM process_heartbeat"),
        0
    );
    assert_eq!(scalar(dir.path(), "SELECT count(*) FROM game_lease"), 0);
    let opened = open_in(dir.path());
    assert!(!opened.report.recovery.scan_failed);
}

// ------------------------------------------------------- errors that leave chess.db untouched

/// CT-ST-053: a backup that is not a verified database is `Corrupt`; nothing is touched.
#[test]
fn ct_st_053_a_backup_that_does_not_verify_leaves_everything_untouched() {
    let dir = TempDir::new().unwrap();
    let _good = build_world(dir.path());
    let before = untouched(dir.path());
    let garbage = dir.path().join("backups/chess-garbage.db");
    fs::write(&garbage, vec![7u8; 4096]).unwrap();
    let before_names = names(&dir.path().join("backups"));
    let err = restore(dir.path(), &garbage).unwrap_err();
    assert!(matches!(err, StoreError::Corrupt), "{err:?}");
    assert_eq!(untouched(dir.path()), before);
    assert_eq!(names(&dir.path().join("backups")), before_names);

    // An empty database (user_version 0) is not a store either.
    let empty = dir.path().join("backups/chess-empty.db");
    Connection::open(&empty)
        .unwrap()
        .execute_batch("SELECT 1")
        .unwrap();
    let err = restore(dir.path(), &empty).unwrap_err();
    assert!(matches!(err, StoreError::Corrupt), "{err:?}");

    // A backup that does not exist is `Unavailable`, not `Corrupt`.
    let err = restore(dir.path(), &dir.path().join("backups/nope.db")).unwrap_err();
    assert!(matches!(err, StoreError::Unavailable { .. }), "{err:?}");
}

/// 3.9.3 step 1: another live process refuses the restore with `Exclusive{Restore}`; this
/// process's own registry row does not.
#[test]
fn another_live_process_refuses_the_restore_and_our_own_row_does_not() {
    let dir = TempDir::new().unwrap();
    let backup = build_world(dir.path());
    let pid_now = std::process::id();
    let register = |owner: String| {
        raw(dir.path())
            .execute(
                "INSERT OR REPLACE INTO process_heartbeat (owner, build_version, heartbeat_at) VALUES (?1, 'test', ?2)",
                rusqlite::params![owner, CLOCK_MS],
            )
            .unwrap();
    };
    register(format!("server:{pid_now}"));
    let before = untouched(dir.path());
    let err = restore(dir.path(), &backup).unwrap_err();
    assert!(
        matches!(
            err,
            StoreError::Exclusive {
                reason: chess_store::ExclusiveReason::Restore
            }
        ),
        "{err:?}"
    );
    assert_eq!(untouched(dir.path()), before);

    // Our own row (kind cli, our pid) is not "another" process.
    raw(dir.path())
        .execute("DELETE FROM process_heartbeat", [])
        .unwrap();
    register(format!("cli:{pid_now}"));
    restore(dir.path(), &backup).unwrap();
}

/// A heartbeat that is stale or of a dead pid is not a live process.
#[test]
fn a_stale_or_dead_process_row_does_not_refuse_the_restore() {
    let dir = TempDir::new().unwrap();
    let backup = build_world(dir.path());
    let c = raw(dir.path());
    c.execute("DELETE FROM process_heartbeat", []).unwrap();
    c.execute(
        "INSERT INTO process_heartbeat VALUES ('server:4000001', 'test', ?1)",
        [CLOCK_MS],
    )
    .unwrap();
    c.execute(
        "INSERT INTO process_heartbeat VALUES (?1, 'test', ?2)",
        rusqlite::params![
            format!("desktop:{}", std::process::id()),
            CLOCK_MS - 3_600_000
        ],
    )
    .unwrap();
    drop(c);
    restore(dir.path(), &backup).unwrap();
}

/// A journal whose lock another descriptor holds is a live writer: `Exclusive{Restore}`.
#[test]
fn a_locked_journal_refuses_the_restore() {
    let dir = TempDir::new().unwrap();
    let backup = build_world(dir.path());
    let store = open_in(dir.path()).store;
    let (writer, _) = block_on(store.journal().unwrap().open_for_resume(&store, &gid(50))).unwrap();
    let writer = writer.unwrap();
    block_on(store.deregister_process()).unwrap();
    let before = untouched(dir.path());
    let err = restore(dir.path(), &backup).unwrap_err();
    assert!(
        matches!(
            err,
            StoreError::Exclusive {
                reason: chess_store::ExclusiveReason::Restore
            }
        ),
        "{err:?}"
    );
    assert_eq!(untouched(dir.path()), before);
    drop(writer);
}

/// CT-ST-081: restoring a copy of an older schema runs the migration **before** the journals
/// are replayed (backup, migrate, replay), and the result is at this build's version.
#[test]
fn ct_st_081_a_backup_of_an_older_schema_is_migrated_before_the_replay() {
    let dir = TempDir::new().unwrap();
    let backup = build_world(dir.path());
    let v2 = common::v2();
    let report = block_on(
        service(dir.path())
            .with_migrator(v2)
            .restore(backup.clone()),
    )
    .unwrap();
    assert_eq!(report.migrated_from, Some(1));
    assert_eq!(scalar(dir.path(), "PRAGMA user_version"), 2);
    assert_eq!(
        scalar(dir.path(), "SELECT count(*) FROM note"),
        0,
        "the new table exists"
    );
    assert_eq!(
        moves_of(dir.path(), 50),
        3,
        "and the journals were replayed"
    );
}

/// A backup newer than this build is `SchemaTooNew`; nothing is touched.
#[test]
fn a_backup_newer_than_this_build_is_schema_too_new_and_changes_nothing() {
    let dir = TempDir::new().unwrap();
    let _ = build_world(dir.path());
    let newer = dir.path().join("backups/chess-v9.db");
    {
        let c = Connection::open(&newer).unwrap();
        c.execute_batch("CREATE TABLE t (x INTEGER); PRAGMA user_version = 9;")
            .unwrap();
    }
    let before = untouched(dir.path());
    let err = restore(dir.path(), &newer).unwrap_err();
    assert!(
        matches!(err, StoreError::SchemaTooNew { db: 9, app: 1 }),
        "{err:?}"
    );
    assert_eq!(untouched(dir.path()), before);
}

/// SchemaTooNew must not be raised for a restore the build can do: the guard is not vacuous.
#[test]
fn a_backup_at_this_builds_version_is_not_too_new() {
    let dir = TempDir::new().unwrap();
    let backup = build_world(dir.path());
    assert!(restore(dir.path(), &backup).is_ok());
}

/// The restore runs from a directory that has **no `chess.db`** (the store was lost): the
/// backup is installed and nothing is kept aside.
#[test]
fn restore_into_a_directory_without_chess_db_keeps_nothing_aside() {
    let dir = TempDir::new().unwrap();
    let backup = build_world(dir.path());
    for name in ["chess.db", "chess.db-wal", "chess.db-shm"] {
        let _ = fs::remove_file(dir.path().join(name));
    }
    let report = restore(dir.path(), &backup).unwrap();
    assert_eq!(report.aside, None);
    assert_eq!(moves_of(dir.path(), 50), 3);
}

/// A damaged `chess.db` (the usual reason to restore) is kept aside byte for byte.
#[test]
fn a_damaged_chess_db_is_kept_aside_byte_for_byte() {
    let dir = TempDir::new().unwrap();
    let backup = build_world(dir.path());
    for name in ["chess.db-wal", "chess.db-shm"] {
        let _ = fs::remove_file(dir.path().join(name));
    }
    fs::write(dir.path().join("chess.db"), vec![0xAB; 8192]).unwrap();
    let report = restore(dir.path(), &backup).unwrap();
    assert_eq!(fs::read(report.aside.unwrap()).unwrap(), vec![0xAB; 8192]);
    assert_eq!(moves_of(dir.path(), 50), 3);
}

// ------------------------------------------------------- DD-ST-020 (the part C addition)

/// A store created by an open holds nothing to back up: that open writes no automatic backup
/// (a copy of an empty schema would postpone the first real one by 24 h), the next one does.
#[test]
fn a_first_launch_writes_no_automatic_backup_and_the_next_start_does() {
    let dir = TempDir::new().unwrap();
    drop(open_in(dir.path()));
    assert_eq!(fs::read_dir(dir.path().join("backups")).unwrap().count(), 0);
    drop(open_in(dir.path()));
    assert_eq!(fs::read_dir(dir.path().join("backups")).unwrap().count(), 1);
}

// ------------------------------------------------------- more cases (mutant-driven)

/// A stage file that an earlier killed restore left is replaced, not an error.
#[test]
fn a_stale_stage_file_of_an_earlier_restore_is_removed_first() {
    let dir = TempDir::new().unwrap();
    let backup = build_world(dir.path());
    fs::write(
        dir.path().join("chess.db.restoring"),
        b"left by a killed restore",
    )
    .unwrap();
    fs::write(dir.path().join("chess.db.restoring-wal"), b"stale wal").unwrap();
    restore(dir.path(), &backup).unwrap();
    assert_eq!(moves_of(dir.path(), 50), 3);
    assert!(!dir.path().join("chess.db.restoring").exists());
    assert!(!dir.path().join("chess.db.restoring-wal").exists());
}

/// The old `-wal` and `-shm` go aside with the old database (byte for byte) and never stay
/// beside the new `chess.db`, where SQLite would apply them to a file they do not belong to.
#[test]
fn the_old_wal_and_shm_go_aside_and_do_not_stay_beside_the_new_database() {
    let dir = TempDir::new().unwrap();
    let backup = build_world(dir.path());
    fs::write(dir.path().join("chess.db"), vec![0xCD; 4096]).unwrap();
    fs::write(dir.path().join("chess.db-wal"), vec![0x11; 512]).unwrap();
    fs::write(dir.path().join("chess.db-shm"), vec![0x22; 256]).unwrap();
    let report = restore(dir.path(), &backup).unwrap();
    let aside = report.aside.unwrap();
    let with = |suffix: &str| {
        let mut name = aside.clone().into_os_string();
        name.push(suffix);
        std::path::PathBuf::from(name)
    };
    assert_eq!(fs::read(with("-wal")).unwrap(), vec![0x11; 512]);
    // The `-shm` is a rebuildable index that any reader rewrites: it is kept, not compared.
    assert!(with("-shm").exists());
    assert!(
        !dir.path().join("chess.db-wal").exists(),
        "no stale wal beside the new file"
    );
    assert!(!dir.path().join("chess.db-shm").exists());
    assert_eq!(moves_of(dir.path(), 50), 3);
}

/// A human-computer game that restore creates holds only the human's slot (architecture 7.4).
#[test]
fn a_created_human_computer_game_holds_only_the_humans_slot() {
    let dir = TempDir::new().unwrap();
    let backup = build_world(dir.path());
    let store = open_in(dir.path()).store;
    block_on(store.insert_computers(vec![common::computer(10, "Bot", 1, 0, 3)])).unwrap();
    let w = store.journal().unwrap().create(&gid(64)).unwrap();
    world::append(&w, 20_000, world::start_hc(64, 3, 10));
    drop(w);
    block_on(store.deregister_process()).unwrap();
    drop(store);
    // The computer is not in the (older) backup: the game cannot be restored. Put it there.
    {
        let c = Connection::open(&backup).unwrap();
        c.execute_batch("PRAGMA foreign_keys = ON").unwrap();
        let live = raw(dir.path());
        let (name, cat): (String, String) = live
            .query_row(
                "SELECT name, start_category FROM player WHERE uuid = ?1",
                [game_uuid(10)],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        c.execute(
            "INSERT INTO player (uuid, kind, name, start_category, strict_elo, training_elo, created_at) VALUES (?1, 'computer', ?2, ?3, 800, 800, 1)",
            rusqlite::params![game_uuid(10), name, cat],
        )
        .unwrap();
        let key: i64 = c.last_insert_rowid();
        c.execute(
            "INSERT INTO computer_profile VALUES (?1, 1, 0, 3, 8, 500, 1500, 20, 2)",
            [key],
        )
        .unwrap();
        for track in ["strict", "training"] {
            c.execute(
                "INSERT INTO rating_history (player_id, track, game_id, rating_before, rating_after, k, at) VALUES (?1, ?2, NULL, 800, 800, 0, 1)",
                rusqlite::params![key, track],
            )
            .unwrap();
        }
    }
    let report = restore(dir.path(), &backup).unwrap();
    assert_eq!(report.games_created, vec![gid(64)], "{report:?}");
    assert_eq!(
        scalar(
            dir.path(),
            "SELECT count(*) FROM unfinished_slot WHERE game_id = (SELECT id FROM game WHERE uuid = '00000000-0000-0000-0000-000000000040')"
        ),
        1,
        "one slot: the human's"
    );
}

/// ELO-1 backstop: a backup whose Player's stored rating does not match its history makes the
/// finalize of a replayed game produce a broken chain; the restore refuses (`InvariantViolated`)
/// and touches nothing.
#[test]
fn a_replay_that_breaks_the_rating_invariant_refuses_the_restore() {
    let dir = TempDir::new().unwrap();
    let backup = build_world(dir.path());
    Connection::open(&backup)
        .unwrap()
        .execute(
            "UPDATE player SET strict_elo = 1500 WHERE uuid = ?1",
            [game_uuid(3)],
        )
        .unwrap();
    let before = world::untouched(dir.path());
    let err = restore(dir.path(), &backup).unwrap_err();
    assert!(matches!(err, StoreError::InvariantViolated), "{err:?}");
    assert_eq!(world::untouched(dir.path()), before);
}

/// A computer-computer game that restore creates holds a slot for each computer.
#[test]
fn a_created_computer_game_holds_a_slot_for_each_computer() {
    let dir = TempDir::new().unwrap();
    let backup = build_world(dir.path());
    let store = open_in(dir.path()).store;
    block_on(store.insert_computers(vec![
        common::computer(10, "Bot A", 1, 0, 3),
        common::computer(11, "Bot B", 1, 1, 4),
    ]))
    .unwrap();
    let mut start = match world::start(65, 10, 11) {
        chess_store::journal::format::Payload::Start(s) => s,
        _ => unreachable!(),
    };
    start.white_kind = chess_store::journal::format::SeatKind::Computer;
    start.black_kind = chess_store::journal::format::SeatKind::Computer;
    start.matchup = "cc".into();
    start.clock_spec = None;
    let w = store.journal().unwrap().create(&gid(65)).unwrap();
    world::append(
        &w,
        20_000,
        chess_store::journal::format::Payload::Start(start),
    );
    drop(w);
    block_on(store.deregister_process()).unwrap();
    drop(store);
    {
        // Put both computers (and their histories) into the older backup.
        let live = raw(dir.path());
        let c = Connection::open(&backup).unwrap();
        for (n, seed_index) in [(10u128, 0), (11, 1)] {
            let name: String = live
                .query_row(
                    "SELECT name FROM player WHERE uuid = ?1",
                    [game_uuid(n)],
                    |r| r.get(0),
                )
                .unwrap();
            c.execute(
                "INSERT INTO player (uuid, kind, name, start_category, strict_elo, training_elo, created_at) VALUES (?1, 'computer', ?2, 'beginner', 800, 800, 1)",
                rusqlite::params![game_uuid(n), name],
            )
            .unwrap();
            let key = c.last_insert_rowid();
            c.execute(
                "INSERT INTO computer_profile VALUES (?1, 1, ?2, ?3, 8, 500, 1500, 20, 2)",
                rusqlite::params![key, seed_index, 3 + seed_index],
            )
            .unwrap();
            for track in ["strict", "training"] {
                c.execute(
                    "INSERT INTO rating_history (player_id, track, game_id, rating_before, rating_after, k, at) VALUES (?1, ?2, NULL, 800, 800, 0, 1)",
                    rusqlite::params![key, track],
                )
                .unwrap();
            }
        }
    }
    let report = restore(dir.path(), &backup).unwrap();
    assert_eq!(report.games_created, vec![gid(65)], "{report:?}");
    assert_eq!(
        scalar(
            dir.path(),
            "SELECT count(*) FROM unfinished_slot WHERE game_id = (SELECT id FROM game WHERE uuid = '00000000-0000-0000-0000-000000000041')"
        ),
        2
    );
}
