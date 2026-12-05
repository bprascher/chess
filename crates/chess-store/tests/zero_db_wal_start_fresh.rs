//! FIND-CR54-REV-01 (`chess-a0r.3.132`), ruling A (G2 passed by Brian Prascher, 2026-12-03):
//! "start fresh" completes for a zero-length `chess.db` beside a non-empty `-wal` and moves the
//! `-wal` into the archive. Cases T-1, T-2 (a directory with no provenance trace; the others are
//! in `create_fresh_interrupt.rs` with T-3) and T-8 of the ruling proposal; T-4 is in
//! `create_fresh.rs`.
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
use std::path::Path;
use std::time::Duration;

use chess_store::fault::FaultPlan;
use chess_store::{DataDir, OpenedStore, SetAside, Store, StoreError, StoreId};
use common::wal::wal_forms;
use common::world::build_world;
use common::{block_on, options, try_open};
use tempfile::TempDir;
use uuid::Uuid;

const EIO: i32 = 5;
const OLD_UUID: u128 = 0x0132;
const POINTS: [&str; 3] = [
    "set_aside.after_reserve",
    "set_aside.after_rename",
    "set_aside.sync",
];

fn create_fresh(root: &Path) -> Result<(OpenedStore, SetAside), StoreError> {
    block_on(Store::create_fresh(options(root)))
}

/// Every regular file below `root` with its bytes.
fn files(root: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut out = BTreeMap::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
            } else {
                let rel = path
                    .strip_prefix(root)
                    .unwrap()
                    .to_str()
                    .unwrap()
                    .to_owned();
                out.insert(rel, fs::read(&path).unwrap());
            }
        }
    }
    out
}

fn identity(root: &Path) -> Uuid {
    DataDir::new(root)
        .read_store_id()
        .unwrap()
        .unwrap()
        .store_uuid
}

/// Every earlier file but `chess.db` is present with its bytes, exactly once, at its place or
/// in one `missing-*` folder.
fn assert_preserved(before: &BTreeMap<String, Vec<u8>>, root: &Path, what: &str) {
    let now = files(root);
    for (rel, bytes) in before.iter().filter(|(rel, _)| *rel != "chess.db") {
        let found = now
            .iter()
            .filter(|(k, v)| {
                let archived = k
                    .split_once('/')
                    .is_some_and(|(top, rest)| top.starts_with("missing-") && rest == rel);
                // A new store writes its own `store.id` and sidecars at the root.
                (archived || *k == rel) && *v == bytes
            })
            .count();
        assert_eq!(found, 1, "{what}: {rel}");
    }
}

fn zero_database(root: &Path, wal: &[u8]) {
    fs::write(root.join("chess.db"), b"").unwrap();
    fs::write(root.join("chess.db-wal"), wal).unwrap();
}

/// A zero-length `chess.db` beside `wal` with no provenance trace: `store.id` at most, and an
/// unnamed `chess.db*` file.
fn bare(root: &Path, wal: &[u8], with_id: bool) {
    if with_id {
        DataDir::new(root)
            .write_store_id(&StoreId {
                store_uuid: Uuid::from_u128(OLD_UUID),
                created_at: 1,
            })
            .unwrap();
    }
    fs::write(root.join("chess.db.old"), b"unnamed copy").unwrap();
    zero_database(root, wal);
}

/// The world of `build_world` (a backup, a live and a done journal) with `chess.db` truncated.
fn world(root: &Path, wal: &[u8], with_id: bool) {
    build_world(root);
    let _ = fs::remove_file(root.join("chess.db-shm"));
    zero_database(root, wal);
    if !with_id {
        fs::remove_file(root.join("store.id")).unwrap();
    }
}

/// T-1.
#[test]
fn t1_start_fresh_completes_and_archives_the_wal_byte_for_byte() {
    type Build = fn(&Path, &[u8], bool);
    for (label, wal) in wal_forms() {
        for (shape, build) in [("bare", bare as Build), ("world", world as Build)] {
            for with_id in [false, true] {
                let what = format!("{label} {shape} store.id={with_id}");
                let dir = TempDir::new().unwrap();
                let root = dir.path();
                build(root, &wal, with_id);
                let old_id = with_id.then(|| identity(root));
                let before = files(root);
                assert!(
                    matches!(try_open(root), Err(StoreError::Missing)),
                    "{what}: open"
                );
                assert_eq!(files(root), before, "{what}: a refused open changed files");

                let (opened, aside) =
                    create_fresh(root).unwrap_or_else(|e| panic!("{what}: {e:?}"));
                assert!(opened.report.first_launch, "{what}");
                assert_eq!(
                    fs::read(aside.dir.join("chess.db-wal")).unwrap(),
                    wal,
                    "{what}"
                );
                assert_preserved(&before, root, &what);
                let new_id = identity(root);
                if let Some(old) = old_id {
                    assert_ne!(new_id, old, "{what}: the earlier identity");
                }
                drop(opened);
                let again = try_open(root).unwrap_or_else(|e| panic!("{what}: reopen {e:?}"));
                assert!(!again.report.first_launch, "{what}");
                assert_eq!(identity(root), new_id, "{what}");
            }
        }
    }
}

/// T-2 for a directory with no provenance trace: `open` answers `Missing` while the `-wal` is
/// at its place; no earlier byte is lost at any boundary; a retry completes.
#[test]
fn t2_an_interrupted_start_fresh_without_provenance_loses_no_earlier_byte() {
    for (label, wal) in wal_forms() {
        for with_id in [false, true] {
            let reached: Vec<(&str, u32)> = {
                let dir = TempDir::new().unwrap();
                bare(dir.path(), &wal, with_id);
                let mut plan = FaultPlan::new();
                for point in POINTS {
                    plan = plan.delay(point, Duration::ZERO);
                }
                let guard = plan.install(dir.path()).unwrap();
                create_fresh(dir.path()).unwrap();
                POINTS
                    .iter()
                    .flat_map(|p| (0..guard.hits(p)).map(move |n| (*p, n)))
                    .collect()
            };
            assert!(!reached.is_empty());
            for (point, n) in reached {
                let what = format!("{label} store.id={with_id} {point}@{n}");
                let dir = TempDir::new().unwrap();
                let root = dir.path();
                bare(root, &wal, with_id);
                let before = files(root);
                {
                    let guard = FaultPlan::new()
                        .errno(point, EIO)
                        .skip(n)
                        .install(root)
                        .unwrap();
                    assert!(create_fresh(root).is_err(), "{what}: no error");
                    assert_eq!(guard.fired(point), 1, "{what}");
                }
                assert_preserved(&before, root, &what);
                if root.join("chess.db-wal").exists() {
                    let state = files(root);
                    assert!(
                        matches!(try_open(root), Err(StoreError::Missing)),
                        "{what}: open"
                    );
                    assert_eq!(files(root), state, "{what}: a refused open changed files");
                    let (opened, _) =
                        create_fresh(root).unwrap_or_else(|e| panic!("{what}: retry {e:?}"));
                    assert!(opened.report.first_launch, "{what}");
                } else {
                    // The `-wal` is archived and no provenance trace exists: a new store.
                    let opened = try_open(root).unwrap_or_else(|e| panic!("{what}: open {e:?}"));
                    assert!(opened.report.first_launch, "{what}");
                }
                assert_preserved(&before, root, &what);
                if with_id {
                    assert_ne!(identity(root), Uuid::from_u128(OLD_UUID), "{what}");
                }
            }
        }
    }
}

/// T-8: a `chess.db` that is not a regular file stays refused, also when it is a symlink to a
/// zero-length file with a `-wal` beside the link and beside the target. The schema-bearing,
/// committed-WAL and unreadable cases are in `create_fresh.rs`.
#[test]
fn t8_a_chess_db_that_is_not_a_regular_file_is_still_refused_and_nothing_moves() {
    for (label, wal) in wal_forms() {
        for linked in [false, true] {
            let what = format!("{label} symlink={linked}");
            let dir = TempDir::new().unwrap();
            let root = dir.path();
            if linked {
                fs::write(root.join("target"), b"").unwrap();
                fs::write(root.join("target-wal"), &wal).unwrap();
                symlink(root.join("target"), root.join("chess.db")).unwrap();
            } else {
                fs::create_dir(root.join("chess.db")).unwrap();
            }
            fs::write(root.join("chess.db-wal"), &wal).unwrap();
            fs::write(root.join("store.id"), b"old id").unwrap();
            let before = files(root);
            let result = create_fresh(root).map(|(_, aside)| aside);
            assert!(
                matches!(result, Err(StoreError::StoreExists)),
                "{what}: {result:?}"
            );
            assert_eq!(files(root), before, "{what}");
        }
    }
}
