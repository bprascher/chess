//! GATE-109 Store-owned kill points not covered by the Part C restore campaign.
//! Each child runs the real RestoreService. The parent SIGKILLs on the failpoint marker,
//! reopens the old or restored store, checks integrity, then completes the restore.
#![cfg(feature = "test-support")]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "integration-test harness helpers abort a failing fixture"
)]

use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, mpsc};
use std::time::Duration;

use chess_domain::{Category, PlayerId};
use chess_store::fault::{FaultPlan, KILL_MARKER};
use chess_store::{DataDir, NewPlayer, RestoreService, Store, StoreOptions};
use rusqlite::Connection;
use tempfile::TempDir;

const ENV_DIR: &str = "CHESS_STORE_GATE109_DIR";
const ENV_PLAN: &str = "CHESS_STORE_GATE109_PLAN";
const ENV_BACKUP: &str = "CHESS_STORE_GATE109_BACKUP";

fn service(dir: &Path) -> RestoreService {
    RestoreService::new(DataDir::new(dir))
        .with_process("cli", "gate109-kill-test")
        .with_clock(Arc::new(|| 1_700_000_000_000))
}

fn block_on<F: std::future::Future>(future: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap()
        .block_on(future)
}

fn open_store(dir: &Path) -> chess_store::OpenedStore {
    let clock: chess_store::WallClock = Arc::new(|| 1_700_000_000_000);
    block_on(Store::open(
        StoreOptions::new(DataDir::new(dir)).with_clock(clock),
    ))
    .unwrap()
}

fn player(n: u128, name: &str) -> NewPlayer {
    NewPlayer {
        id: PlayerId::from_uuid(uuid::Uuid::from_u128(n)),
        name: name.to_owned(),
        start_category: Category::Novice,
        strict_elo: 1200,
        training_elo: 1200,
        preferences_json: "{\"v\":1}".to_owned(),
    }
}

fn build_fixture(dir: &Path) -> PathBuf {
    fs::create_dir_all(dir.join("backups")).unwrap();
    let opened = open_store(dir);
    block_on(opened.store.register_player(player(1, "Before backup"))).unwrap();
    block_on(opened.store.deregister_process()).unwrap();
    drop(opened);

    let backup = dir.join("backups/gate109.db");
    let conn = Connection::open(dir.join("chess.db")).unwrap();
    conn.execute("VACUUM INTO ?1", [backup.to_str().unwrap()])
        .unwrap();
    drop(conn);

    let opened = open_store(dir);
    block_on(opened.store.register_player(player(2, "After backup"))).unwrap();
    block_on(opened.store.deregister_process()).unwrap();
    drop(opened);
    backup
}

fn raw(dir: &Path) -> Connection {
    Connection::open(dir.join("chess.db")).unwrap()
}

#[test]
fn gate109_restore_kill_child_entry() {
    let Ok(dir) = std::env::var(ENV_DIR) else {
        return;
    };
    let plan = FaultPlan::parse(&std::env::var(ENV_PLAN).expect("plan")).expect("plan syntax");
    let backup = PathBuf::from(std::env::var(ENV_BACKUP).expect("backup"));
    let _guard = plan.install(Path::new(&dir)).expect("registered failpoint");
    let result = block_on(service(Path::new(&dir)).restore(backup));
    assert!(result.is_ok(), "restore returned {result:?}");
}

fn kill_child(dir: &Path, backup: &Path, name: &str) {
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "gate109_restore_kill_child_entry",
            "--nocapture",
            "--test-threads=1",
        ])
        .env(ENV_DIR, dir)
        .env(ENV_PLAN, format!("{name}=kill"))
        .env(ENV_BACKUP, backup)
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let stderr = child.stderr.take().unwrap();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(stderr).lines().map_while(Result::ok) {
            if let Some(hit) = line.strip_prefix(&format!("{KILL_MARKER} ")) {
                let _ = tx.send(hit.to_owned());
                return;
            }
        }
    });
    match rx.recv_timeout(Duration::from_secs(60)) {
        Ok(hit) => {
            assert_eq!(hit, name);
            child.kill().unwrap();
            let _ = child.wait().unwrap();
        }
        Err(mpsc::RecvTimeoutError::Disconnected) => {
            let status = child.wait().unwrap();
            panic!("child ended before {name} (status {status})");
        }
        Err(mpsc::RecvTimeoutError::Timeout) => {
            let _ = child.kill();
            let _ = child.wait();
            panic!("child did not reach {name} within 60 s");
        }
    }
}

fn assert_reopened_and_restored(dir: &Path, backup: &Path, expect_post_backup_player: bool) {
    let integrity: String = raw(dir)
        .query_row("PRAGMA integrity_check", [], |row| row.get(0))
        .unwrap();
    assert_eq!(integrity, "ok");
    {
        let opened = open_store(dir);
        block_on(opened.store.deregister_process()).unwrap();
    }
    let after_restart: i64 = raw(dir)
        .query_row(
            "SELECT count(*) FROM player WHERE name = 'After backup'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(
        after_restart,
        if expect_post_backup_player { 1 } else { 0 },
        "restart preserves the state at the kill point"
    );
    block_on(service(dir).restore(backup.to_path_buf())).unwrap();
    let after_restore: i64 = raw(dir)
        .query_row(
            "SELECT count(*) FROM player WHERE name = 'After backup'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(after_restore, 0, "restore returns to the backup snapshot");
}

fn kill_and_recover(name: &str, swapped: bool, with_wal_sidecars: bool) {
    let dir = TempDir::new().unwrap();
    let backup = build_fixture(dir.path());
    let initial_post_backup_player: i64 = raw(dir.path())
        .query_row(
            "SELECT count(*) FROM player WHERE name = 'After backup'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(initial_post_backup_player, 1, "fixture differs from backup");
    let held_connection = if with_wal_sidecars {
        let conn = Connection::open(dir.path().join("chess.db")).unwrap();
        conn.pragma_update(None, "journal_mode", "WAL").unwrap();
        let mode: String = conn
            .pragma_query_value(None, "journal_mode", |row| row.get(0))
            .unwrap();
        assert_eq!(mode.to_ascii_lowercase(), "wal");
        conn.execute(
            "UPDATE player SET strict_elo = 1210 WHERE name = 'After backup'",
            [],
        )
        .unwrap();
        assert!(dir.path().join("chess.db-wal").exists());
        assert!(dir.path().join("chess.db-shm").exists());
        Some(conn)
    } else {
        None
    };

    kill_child(dir.path(), &backup, name);
    drop(held_connection);
    let post_backup_player_at_kill: i64 = raw(dir.path())
        .query_row(
            "SELECT count(*) FROM player WHERE name = 'After backup'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(
        post_backup_player_at_kill,
        if swapped { 0 } else { 1 },
        "state at kill point"
    );
    assert_reopened_and_restored(dir.path(), &backup, !swapped);
}

#[test]
fn kill_at_restore_unlink_old_wal_reopens_and_completes_restore() {
    kill_and_recover("restore.unlink_old_wal", false, true);
}

#[test]
fn kill_at_restore_unlink_old_shm_reopens_and_completes_restore() {
    kill_and_recover("restore.unlink_old_shm", false, true);
}

#[test]
fn kill_at_restore_rename_staged_reopens_and_completes_restore() {
    kill_and_recover("restore.rename_staged", false, false);
}
