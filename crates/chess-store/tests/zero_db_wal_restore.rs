//! FIND-132-1 (`chess-a0r.3.143`): a restore must never open a zero-length database file, because
//! SQLite deletes a non-empty `-wal` beside it, even on a read-only open. Cases T-5 to T-7 of
//! the ruling proposal for FIND-CR54-REV-01 and review conditions R1-03 and R1-04.
//!
//! Process interruption only. It says nothing about power loss or other volumes.
#![cfg(feature = "test-support")]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "integration-test crate: clippy.toml allows these only inside #[test] functions, and the helpers here exist to abort a failing fixture"
)]

mod common;

use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use chess_store::fault::FaultPlan;
use chess_store::{DataDir, RestoreReport, RestoreService, StoreError};
use common::wal::wal_forms;
use common::world::{build_world, dir_names};
use common::{block_on, child, raw, try_open};
use tempfile::TempDir;

const EIO: i32 = 5;
const ENV_DIR: &str = "CHESS_STORE_ZW_RESTORE_DIR";
const ENV_PLAN: &str = "CHESS_STORE_ZW_RESTORE_PLAN";
const ENV_BACKUP: &str = "CHESS_STORE_ZW_RESTORE_BACKUP";
const SWAP_POINTS: [&str; 3] = [
    "restore.after_aside",
    "restore.unlink_old_wal",
    "restore.rename_staged",
];

fn restore(dir: &Path, backup: &Path) -> Result<RestoreReport, StoreError> {
    block_on(
        RestoreService::new(DataDir::new(dir))
            .with_process("cli", "test")
            .with_clock(Arc::new(|| 1_700_000_000_000))
            .restore(backup.to_path_buf()),
    )
}

/// The world of `build_world` with `chess.db` truncated to zero bytes beside `wal`.
fn zero_world(dir: &Path, wal: &[u8]) -> PathBuf {
    let backup = build_world(dir);
    let _ = fs::remove_file(dir.join("chess.db-shm"));
    fs::write(dir.join("chess.db"), b"").unwrap();
    fs::write(dir.join("chess.db-wal"), wal).unwrap();
    backup
}

/// Every path below `root` with its bytes (`None` for a directory).
fn tree(root: &Path) -> BTreeMap<String, Option<Vec<u8>>> {
    let mut out = BTreeMap::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let rel = path
                .strip_prefix(root)
                .unwrap()
                .to_str()
                .unwrap()
                .to_owned();
            if path.is_dir() {
                out.insert(rel, None);
                stack.push(path);
            } else {
                out.insert(rel, Some(fs::read(&path).unwrap()));
            }
        }
    }
    out
}

/// The two trees are equal; a failure names the paths that differ instead of dumping bytes.
fn assert_unchanged(root: &Path, before: &BTreeMap<String, Option<Vec<u8>>>, what: &str) {
    let now = tree(root);
    let differ: Vec<&String> = before
        .keys()
        .chain(now.keys())
        .filter(|k| before.get(*k) != now.get(*k))
        .collect();
    assert!(differ.is_empty(), "{what}: changed {differ:?}");
}

/// The root names under which a `-wal` with exactly these bytes exists.
fn wal_names(dir: &Path, wal: &[u8]) -> Vec<String> {
    dir_names(dir)
        .into_iter()
        .filter(|n| {
            n == "chess.db-wal" || (n.starts_with("chess.db.pre-restore-") && n.ends_with("-wal"))
        })
        .filter(|n| fs::read(dir.join(n)).unwrap() == wal)
        .collect()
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

fn assert_restored_and_wal_kept(dir: &Path, report: &RestoreReport, wal: &[u8], what: &str) {
    let aside = report.aside.clone().unwrap();
    assert_eq!(fs::read(&aside).unwrap(), b"", "{what}: the old database");
    let mut aside_wal = aside.into_os_string();
    aside_wal.push("-wal");
    assert_eq!(
        fs::read(PathBuf::from(aside_wal)).unwrap_or_else(|e| panic!("{what}: no aside -wal: {e}")),
        wal,
        "{what}: the aside -wal"
    );
    assert_eq!(moves_of(dir, 50), 3, "{what}");
    assert_eq!(moves_of(dir, 51), 2, "{what}");
}

/// T-5.
#[test]
fn t5_restore_over_a_zero_length_database_keeps_the_wal_byte_for_byte() {
    for (label, wal) in wal_forms() {
        let dir = TempDir::new().unwrap();
        let backup = zero_world(dir.path(), &wal);
        let report = restore(dir.path(), &backup).unwrap_or_else(|e| panic!("{label}: {e:?}"));
        assert_restored_and_wal_kept(dir.path(), &report, &wal, label);
    }
}

/// T-6: a backup that does not verify.
#[test]
fn t6_a_restore_from_a_corrupt_backup_changes_nothing() {
    for (label, wal) in wal_forms() {
        let dir = TempDir::new().unwrap();
        zero_world(dir.path(), &wal);
        let bad = dir.path().join("backups/bad.db");
        fs::write(&bad, b"not a database, and long enough to be read as one").unwrap();
        let before = tree(dir.path());
        let result = restore(dir.path(), &bad);
        assert!(
            matches!(result, Err(StoreError::Corrupt)),
            "{label}: {result:?}"
        );
        assert_unchanged(dir.path(), &before, label);
    }
}

/// T-6: no `store.id`.
#[test]
fn t6_a_restore_without_store_id_changes_nothing() {
    for (label, wal) in wal_forms() {
        let dir = TempDir::new().unwrap();
        let backup = zero_world(dir.path(), &wal);
        fs::remove_file(dir.path().join("store.id")).unwrap();
        let before = tree(dir.path());
        let result = restore(dir.path(), &backup);
        assert!(
            matches!(result, Err(StoreError::Corrupt)),
            "{label}: {result:?}"
        );
        assert_unchanged(dir.path(), &before, label);
    }
}

/// T-6: injected errors before the swap.
#[test]
fn t6_an_injected_error_before_the_swap_changes_nothing() {
    for (label, wal) in wal_forms() {
        for point in ["restore.after_replay", "restore.before_rename"] {
            let what = format!("{label} {point}");
            let dir = TempDir::new().unwrap();
            let backup = zero_world(dir.path(), &wal);
            let before = tree(dir.path());
            let guard = FaultPlan::new()
                .errno(point, EIO)
                .install(dir.path())
                .unwrap();
            let result = restore(dir.path(), &backup);
            assert_eq!(guard.fired(point), 1, "{what}");
            drop(guard);
            assert!(
                matches!(result, Err(StoreError::Unavailable { .. })),
                "{what}: {result:?}"
            );
            assert_unchanged(dir.path(), &before, &what);
        }
    }
}

/// T-7: a zero-length file given as the backup, with a `-wal` beside it; also a symlink to one.
#[test]
fn t7_a_zero_length_backup_source_is_refused_and_keeps_its_wal() {
    for (label, wal) in wal_forms() {
        for (name, link) in [
            ("backups/zero.db", None),
            ("chess.db.pre-restore-7", None),
            ("backups/zero.db", Some("backups/link.db")),
        ] {
            let what = format!("{label} {name} link={link:?}");
            let dir = TempDir::new().unwrap();
            build_world(dir.path());
            let source = dir.path().join(name);
            fs::write(&source, b"").unwrap();
            fs::write(dir.path().join(format!("{name}-wal")), &wal).unwrap();
            let given = match link {
                Some(link) => {
                    symlink(&source, dir.path().join(link)).unwrap();
                    dir.path().join(link)
                }
                None => source,
            };
            let db = fs::read(dir.path().join("chess.db")).unwrap();
            let result = restore(dir.path(), &given);
            // The healthy `chess.db` is opened for the registry check, which may add its own
            // transient sidecars; the source, its `-wal` and the database are compared.
            assert_eq!(
                fs::read(dir.path().join(format!("{name}-wal"))).ok(),
                Some(wal.clone()),
                "{what}: the -wal beside the source ({result:?})"
            );
            assert_eq!(fs::read(dir.path().join(name)).unwrap(), b"", "{what}");
            assert_eq!(fs::read(dir.path().join("chess.db")).unwrap(), db, "{what}");
            assert!(
                matches!(result, Err(StoreError::Corrupt)),
                "{what}: {result:?}"
            );
            assert!(
                !dir_names(dir.path())
                    .iter()
                    .any(|n| n.starts_with("chess.db.restoring")),
                "{what}: a stage file is left"
            );
        }
    }
}

/// T-7: the zero-length `chess.db` of this state itself, given as the backup.
#[test]
fn t7_the_zero_length_database_given_as_the_backup_is_refused_and_keeps_its_wal() {
    for (label, wal) in wal_forms() {
        let dir = TempDir::new().unwrap();
        zero_world(dir.path(), &wal);
        let before = tree(dir.path());
        let result = restore(dir.path(), &dir.path().join("chess.db"));
        assert!(
            matches!(result, Err(StoreError::Corrupt)),
            "{label}: {result:?}"
        );
        assert_unchanged(dir.path(), &before, label);
    }
}

/// R1-03: an injected error at each point of the swap, in this state.
#[test]
fn r1_03_an_error_inside_the_swap_keeps_the_wal_and_a_retry_succeeds() {
    for (label, wal) in wal_forms() {
        for point in SWAP_POINTS {
            let what = format!("{label} {point}");
            let dir = TempDir::new().unwrap();
            let backup = zero_world(dir.path(), &wal);
            let before = tree(dir.path());
            let guard = FaultPlan::new()
                .errno(point, EIO)
                .install(dir.path())
                .unwrap();
            let result = restore(dir.path(), &backup);
            assert_eq!(guard.fired(point), 1, "{what}");
            drop(guard);
            assert!(
                matches!(result, Err(StoreError::Unavailable { .. })),
                "{what}: {result:?}"
            );
            assert_unchanged(dir.path(), &before, &what);
            let report = restore(dir.path(), &backup).unwrap_or_else(|e| panic!("{what}: {e:?}"));
            assert_restored_and_wal_kept(dir.path(), &report, &wal, &what);
        }
    }
}

#[test]
fn child_restore_for_kill() {
    let Ok(dir) = std::env::var(ENV_DIR) else {
        return;
    };
    let plan = FaultPlan::parse(&std::env::var(ENV_PLAN).unwrap()).unwrap();
    let backup = PathBuf::from(std::env::var(ENV_BACKUP).unwrap());
    let _guard = plan.install(Path::new(&dir)).unwrap();
    let _ = restore(Path::new(&dir), &backup);
    println!("CHILD SURVIVED");
}

/// R1-03: a process kill at each point of the swap, in this state.
#[test]
fn r1_03_a_kill_inside_the_swap_keeps_the_wal_and_a_retry_succeeds() {
    for (label, wal) in wal_forms() {
        for point in SWAP_POINTS {
            let what = format!("{label} {point}");
            let dir = TempDir::new().unwrap();
            let backup = zero_world(dir.path(), &wal);
            let spec = format!("{point}=kill");
            let mut spawned = child::spawn(
                "child_restore_for_kill",
                &[
                    (ENV_DIR, dir.path().to_str().unwrap()),
                    (ENV_PLAN, &spec),
                    (ENV_BACKUP, backup.to_str().unwrap()),
                ],
            );
            assert_eq!(
                spawned.killed_at(Duration::from_secs(60)).as_deref(),
                Some(point),
                "{what}"
            );
            spawned.kill();
            let names = wal_names(dir.path(), &wal);
            assert!(!names.is_empty(), "{what}: {:?}", dir_names(dir.path()));
            assert!(
                matches!(try_open(dir.path()), Err(StoreError::Missing)),
                "{what}: open"
            );
            assert_eq!(wal_names(dir.path(), &wal), names, "{what}: after open");
            let report = restore(dir.path(), &backup).unwrap_or_else(|e| panic!("{what}: {e:?}"));
            assert!(
                !wal_names(dir.path(), &wal).is_empty(),
                "{what}: after retry"
            );
            assert!(report.aside.is_some(), "{what}");
            assert_eq!(moves_of(dir.path(), 50), 3, "{what}");
            assert_eq!(moves_of(dir.path(), 51), 2, "{what}");
        }
    }
}
