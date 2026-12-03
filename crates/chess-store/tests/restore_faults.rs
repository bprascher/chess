//! DD-ST-021 failure injection (CT-ST-053, GATE-109 condition 3 `restore.*`): every error that
//! `FaultPlan` can inject before the rename leaves `chess.db`, the journals and the backup as
//! they were and leaves no stage file; the same restore then succeeds. The kill tests are in
//! `restore_kill.rs`.
#![cfg(feature = "test-support")]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "integration-test crate: clippy.toml allows these only inside #[test] functions, and the helpers here exist to abort a failing fixture"
)]

mod common;

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use chess_store::fault::FaultPlan;
use chess_store::{DataDir, RestoreService, StoreError};
use common::world::{build_world, dir_names, untouched};
use common::{block_on, raw};
use rusqlite::Connection;
use tempfile::TempDir;

const EIO: i32 = 5;

fn service(dir: &Path) -> RestoreService {
    RestoreService::new(DataDir::new(dir))
        .with_process("cli", "test")
        .with_clock(Arc::new(|| 1_700_000_000_000))
}

fn moves_of(dir: &Path, game: u128) -> i64 {
    raw(dir)
        .query_row(
            "SELECT count(*) FROM move WHERE game_id = (SELECT id FROM game WHERE uuid = ?1)",
            [uuid::Uuid::from_u128(game).hyphenated().to_string()],
            |r| r.get(0),
        )
        .unwrap()
}

/// With `name` failing (after `skip` hits), the restore fails with an error that is not a
/// success, changes nothing that counts, and the same restore succeeds once the plan is gone.
fn fails_cleanly(name: &str, skip: u32) -> StoreError {
    let dir = TempDir::new().unwrap();
    let backup = build_world(dir.path());
    let before = untouched(dir.path());
    let plan = FaultPlan::new().errno(name, EIO).skip(skip);
    let guard = plan.install(dir.path()).unwrap();
    let error = block_on(service(dir.path()).restore(backup.clone())).unwrap_err();
    assert!(guard.fired(name) >= 1, "{name} never fired");
    drop(guard);
    assert_eq!(untouched(dir.path()), before, "{name}: something changed");
    let left = dir_names(dir.path());
    assert!(
        !left
            .iter()
            .any(|n| n.starts_with("chess.db.restoring") || n.starts_with("chess.db.pre-restore")),
        "{name}: left {left:?}"
    );
    // The same restore now succeeds, with every journaled move.
    block_on(service(dir.path()).restore(backup)).unwrap();
    assert_eq!(moves_of(dir.path(), 50), 3, "{name}");
    assert_eq!(moves_of(dir.path(), 51), 2, "{name}");
    error
}

#[test]
fn ct_st_053_an_error_after_the_replay_leaves_the_original_untouched() {
    assert!(matches!(
        fails_cleanly("restore.after_replay", 0),
        StoreError::Unavailable { .. }
    ));
}

#[test]
fn ct_st_053_an_error_before_the_rename_leaves_the_original_untouched() {
    assert!(matches!(
        fails_cleanly("restore.before_rename", 0),
        StoreError::Unavailable { .. }
    ));
}

#[test]
fn ct_st_053_an_error_after_the_old_database_is_linked_aside_undoes_the_links() {
    // `fails_cleanly` also asserts that no `chess.db.pre-restore-*` name is left behind.
    assert!(matches!(
        fails_cleanly("restore.after_aside", 0),
        StoreError::Unavailable { .. }
    ));
}

#[test]
fn ct_st_053_a_failed_sync_of_the_stage_file_or_directory_leaves_the_original_untouched() {
    for (name, skip) in [
        ("sync.restore_file", 0),
        ("sync.restore_dir", 0), // after the stage is written
        ("sync.restore_dir", 1), // after the old database is linked aside
    ] {
        let error = fails_cleanly(name, skip);
        assert!(
            matches!(error, StoreError::Unavailable { .. }),
            "{name}@{skip}: {error:?}"
        );
    }
}

#[test]
fn ct_st_053_a_failed_copy_or_verification_of_the_stage_leaves_the_original_untouched() {
    for name in [
        "sync.backup_copy_file",
        "sync.backup_copy_dir",
        "backup.verify",
    ] {
        let error = fails_cleanly(name, 0);
        assert!(
            matches!(error, StoreError::BackupFailed { .. }),
            "{name}: {error:?}"
        );
    }
}

#[test]
fn ct_st_053_a_failed_apply_during_the_replay_leaves_the_original_untouched() {
    for name in ["apply.before_commit", "apply.after_commit"] {
        // `apply.after_commit` fails after the commit of the stage: the stage is thrown away.
        let error = fails_cleanly(name, 0);
        assert!(
            matches!(error, StoreError::Unavailable { .. }),
            "{name}: {error:?}"
        );
    }
    // A failure on the second journal (the finalize of game 51) is the same.
    let error = fails_cleanly("apply.before_commit", 2);
    assert!(matches!(error, StoreError::Unavailable { .. }), "{error:?}");
}

/// After the rename nothing can fail the restore: an injected error at `restore.after_rename`
/// and a failed directory sync after the swap are not errors of the restore; a failed sync is
/// reported in `directory_synced`.
#[test]
fn nothing_after_the_rename_fails_the_restore() {
    let dir = TempDir::new().unwrap();
    let backup = build_world(dir.path());
    let guard = FaultPlan::new()
        .errno("restore.after_rename", EIO)
        .install(dir.path())
        .unwrap();
    let report = block_on(service(dir.path()).restore(backup.clone())).unwrap();
    assert_eq!(guard.fired("restore.after_rename"), 1);
    assert!(report.directory_synced);
    assert_eq!(moves_of(dir.path(), 50), 3);
    drop(guard);

    // The third `sync.restore_dir` is the one after the rename (stage, aside, rename).
    let dir = TempDir::new().unwrap();
    let backup = build_world(dir.path());
    let guard = FaultPlan::new()
        .errno("sync.restore_dir", EIO)
        .skip(2)
        .install(dir.path())
        .unwrap();
    let report = block_on(service(dir.path()).restore(backup)).unwrap();
    assert!(guard.fired("sync.restore_dir") >= 1);
    assert!(!report.directory_synced);
    assert_eq!(moves_of(dir.path(), 50), 3);
}

/// Each failed pre-rename filesystem operation must restore the original active database and
/// sidecar names. The marker is committed to a live WAL so a test that checks only `chess.db`
/// bytes cannot accidentally pass after losing committed WAL state.
#[test]
fn ct_st_053_a_failed_sidecar_unlink_or_staged_rename_keeps_old_wal_state_readable() {
    for name in [
        "restore.unlink_old_wal",
        "restore.unlink_old_shm",
        "restore.rename_staged",
    ] {
        let dir = TempDir::new().unwrap();
        let backup = build_world(dir.path());
        let conn = raw(dir.path());
        conn.pragma_update(None, "journal_mode", "WAL").unwrap();
        conn.pragma_update(None, "wal_autocheckpoint", 0).unwrap();
        conn.execute_batch(
            "CREATE TABLE wal_marker (id INTEGER PRIMARY KEY, value TEXT NOT NULL); \
             INSERT INTO wal_marker VALUES (1, 'committed-before-restore');",
        )
        .unwrap();
        let mode: String = conn
            .pragma_query_value(None, "journal_mode", |row| row.get(0))
            .unwrap();
        assert_eq!(mode.to_ascii_lowercase(), "wal");
        let old_wal = dir.path().join("chess.db-wal");
        let old_shm = dir.path().join("chess.db-shm");
        let wal_before = std::fs::read(&old_wal).unwrap();
        assert!(wal_before.len() > 32, "WAL has no committed frames");

        let guard = FaultPlan::new()
            .errno(name, EIO)
            .install(dir.path())
            .unwrap();
        let error = block_on(service(dir.path()).restore(backup)).unwrap_err();
        assert!(
            matches!(error, StoreError::Unavailable { .. }),
            "{name}: {error:?}"
        );
        assert_eq!(guard.fired(name), 1, "{name} did not fire");
        drop(guard);

        assert!(old_wal.exists(), "{name}: active WAL name was not restored");
        assert!(old_shm.exists(), "{name}: active SHM name was not restored");
        assert_eq!(std::fs::read(&old_wal).unwrap(), wal_before, "{name}");
        drop(conn);

        let reopened = Connection::open(dir.path().join("chess.db")).unwrap();
        let value: String = reopened
            .query_row("SELECT value FROM wal_marker WHERE id = 1", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(value, "committed-before-restore", "{name}");
        let names = dir_names(dir.path());
        assert!(
            !names
                .iter()
                .any(|name| name.starts_with("chess.db.pre-restore")),
            "{name}: failed restore left aside links: {names:?}"
        );
    }
}

/// GATE-109 condition 3 (`chess-a0r.3.60`, the part C names): the real restore reaches every
/// restore failpoint (a zero delay counts a hit and changes nothing).
#[test]
fn the_restore_failpoints_are_reached_by_the_real_restore() {
    let dir = TempDir::new().unwrap();
    let backup = build_world(dir.path());
    let names = [
        "restore.after_replay",
        "restore.before_rename",
        "restore.after_aside",
        "restore.unlink_old_wal",
        "restore.unlink_old_shm",
        "restore.rename_staged",
        "restore.after_rename",
        "sync.restore_file",
        "sync.restore_dir",
    ];
    let mut plan = FaultPlan::new();
    for name in names {
        plan = plan.delay(name, Duration::ZERO);
    }
    let guard = plan.install(dir.path()).unwrap();
    block_on(service(dir.path()).restore(backup)).unwrap();
    for name in names {
        assert!(guard.fired(name) >= 1, "{name} was not reached");
    }
    assert!(guard.fired("sync.restore_dir") >= 3);
}
