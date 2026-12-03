//! DD-ST-021 kill tests (GATE-109 condition 3, NFR-2): a child process runs a real restore with a
//! `Kill` failpoint armed; the parent SIGKILLs it at the marker and then checks the directory
//! exactly as a crash at that point leaves it. Rounds per failpoint: `CHESS_STORE_KILL_ROUNDS`
//! (default 100). Without the feature this file is empty.
//!
//! Invariant after every kill (NFR-2, "no completed move lost"): `chess.db` passes
//! `integrity_check`; the store opens; every journaled move of every game is still available,
//! either in the database or in a retained journal; and the same restore, run again by the
//! parent, succeeds and ends with every move in the database.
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
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, mpsc};
use std::time::Duration;

use chess_store::fault::{FaultPlan, KILL_MARKER};
use chess_store::{DataDir, RestoreService};
use common::world::{build_world, dir_names};
use common::{block_on, gid, open_in, raw};
use tempfile::TempDir;

const ENV_DIR: &str = "CHESS_STORE_RESTORE_KILL_DIR";
const ENV_PLAN: &str = "CHESS_STORE_RESTORE_KILL_PLAN";
const ENV_BACKUP: &str = "CHESS_STORE_RESTORE_KILL_BACKUP";

fn rounds() -> usize {
    std::env::var("CHESS_STORE_KILL_ROUNDS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(100)
}

fn service(dir: &Path) -> RestoreService {
    RestoreService::new(DataDir::new(dir))
        .with_process("cli", "test")
        .with_clock(Arc::new(|| 1_700_000_000_000))
}

/// The child: runs one restore with the plan of the parent installed.
#[test]
fn restore_kill_child_entry() {
    let Ok(dir) = std::env::var(ENV_DIR) else {
        return;
    };
    let plan = FaultPlan::parse(&std::env::var(ENV_PLAN).expect("plan")).expect("plan syntax");
    let backup = PathBuf::from(std::env::var(ENV_BACKUP).expect("backup"));
    let _guard = plan.install(Path::new(&dir)).expect("registered names");
    let result = block_on(service(Path::new(&dir)).restore(backup));
    assert!(result.is_ok(), "the restore ended with {result:?}");
}

/// Runs the child and kills it at the first `Kill` marker. `true` when it was killed.
fn run_child(dir: &Path, backup: &Path, plan: &str) -> bool {
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "restore_kill_child_entry",
            "--nocapture",
            "--test-threads=1",
        ])
        .env(ENV_DIR, dir)
        .env(ENV_PLAN, plan)
        .env(ENV_BACKUP, backup)
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let stderr = child.stderr.take().unwrap();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(stderr).lines().map_while(Result::ok) {
            if let Some(name) = line.strip_prefix(&format!("{KILL_MARKER} ")) {
                let _ = tx.send(name.to_owned());
                return;
            }
        }
    });
    match rx.recv_timeout(Duration::from_secs(60)) {
        Ok(_) => {
            child.kill().unwrap();
            let _ = child.wait().unwrap();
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

fn moves_in_db(dir: &Path, game: u128) -> i64 {
    raw(dir)
        .query_row(
            "SELECT count(*) FROM move WHERE game_id = (SELECT id FROM game WHERE uuid = ?1)",
            [uuid::Uuid::from_u128(game).hyphenated().to_string()],
            |r| r.get(0),
        )
        .unwrap()
}

/// What the directory must satisfy after any kill (the module doc).
fn check_after_kill(dir: &Path, backup: &Path, failpoint: &str) {
    let integrity: String = raw(dir)
        .query_row("PRAGMA integrity_check", [], |r| r.get(0))
        .unwrap();
    assert_eq!(integrity, "ok", "{failpoint}");
    // The retained journals are still there (the restore moves none of them here).
    assert!(
        dir.join("journal")
            .join(format!("{}.jnl", uuid::Uuid::from_u128(50).hyphenated()))
            .exists()
    );
    assert!(
        dir.join("journal/done")
            .join(format!("{}.jnl", uuid::Uuid::from_u128(51).hyphenated()))
            .exists()
    );
    // The store opens (startup recovery runs) and agrees with the invariant.
    {
        let opened = open_in(dir);
        let moves = block_on(opened.store.game_moves(gid(50))).unwrap().len();
        assert!(
            moves == 1 || moves == 3,
            "{failpoint}: game 50 has {moves} moves"
        );
        assert!(
            block_on(opened.store.check_rating_invariant(vec![
                common::pid(1),
                common::pid(2),
                common::pid(3),
                common::pid(4)
            ]))
            .unwrap()
            .is_empty(),
            "{failpoint}"
        );
        block_on(opened.store.deregister_process()).unwrap();
    }
    // The restore can be run again and finishes the job: every journaled move is in chess.db.
    block_on(service(dir).restore(backup.to_path_buf())).unwrap();
    assert_eq!(moves_in_db(dir, 50), 3, "{failpoint}");
    assert_eq!(moves_in_db(dir, 51), 2, "{failpoint}");
    let status: String = raw(dir)
        .query_row(
            "SELECT status FROM game WHERE uuid = '00000000-0000-0000-0000-000000000033'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(status, "completed", "{failpoint}");
}

/// `rounds()` kills at `failpoint`; `swapped` says whether `chess.db` is already the restored
/// one at that point.
fn kill_rounds(failpoint: &str, swapped: bool) {
    let template = TempDir::new().unwrap();
    let backup = build_world(template.path());
    let backup_rel = backup.strip_prefix(template.path()).unwrap().to_path_buf();
    for round in 0..rounds() {
        let dir = TempDir::new().unwrap();
        copy_dir(template.path(), dir.path());
        let backup = dir.path().join(&backup_rel);
        assert!(
            run_child(dir.path(), &backup, &format!("{failpoint}=kill")),
            "round {round}: {failpoint} never fired"
        );
        // Position of the kill relative to the swap.
        let names = dir_names(dir.path());
        let has_stage = names.iter().any(|n| n == "chess.db.restoring");
        let has_aside = names.iter().any(|n| n.starts_with("chess.db.pre-restore"));
        match failpoint {
            "restore.after_replay" | "restore.before_rename" => {
                assert!(has_stage && !has_aside, "round {round}: {names:?}");
                assert_eq!(moves_in_db(dir.path(), 50), 1, "chess.db is untouched");
            }
            "restore.after_aside" => {
                assert!(has_aside, "round {round}: {names:?}");
                assert_eq!(
                    moves_in_db(dir.path(), 50),
                    1,
                    "chess.db is still the old one"
                );
            }
            _ => {
                assert!(
                    swapped && has_aside && !has_stage,
                    "round {round}: {names:?}"
                );
                assert_eq!(
                    moves_in_db(dir.path(), 50),
                    3,
                    "chess.db is the restored one"
                );
            }
        }
        check_after_kill(dir.path(), &backup, failpoint);
    }
}

#[test]
fn a_kill_at_restore_after_replay_loses_no_completed_move() {
    kill_rounds("restore.after_replay", false);
}

#[test]
fn a_kill_at_restore_before_rename_loses_no_completed_move() {
    kill_rounds("restore.before_rename", false);
}

#[test]
fn a_kill_at_restore_after_aside_loses_no_completed_move() {
    kill_rounds("restore.after_aside", false);
}

#[test]
fn a_kill_at_restore_after_rename_loses_no_completed_move() {
    kill_rounds("restore.after_rename", true);
}
