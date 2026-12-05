//! `chess-a0r.3.143.1`: the zero-length shortcuts of `.3.143` and `.3.132` look at metadata only,
//! so they must keep the earlier refusal for a file this process may not open: nothing is moved or
//! deleted. `chess-a0r.3.143.3` (Brian Prascher, G2, 2026-12-04, scope "A"): a live `chess.db`
//! that is a symlink to an empty file is never opened by SQLite, so the `-wal` beside the target
//! is kept by open, restore and start fresh.
//!
//! The permission cases need a user for whom file modes apply (not root). They say nothing about
//! ACLs, macOS privacy controls, power loss or other volumes.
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
use std::fs::{self, OpenOptions, Permissions};
use std::io;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use chess_store::{DataDir, RestoreReport, RestoreService, Store, StoreError, UnavailableCause};
use common::wal::{real_wal_pair, wal_forms};
use common::world::build_world;
use common::{block_on, options};
use tempfile::TempDir;

type Tree = BTreeMap<String, Option<Vec<u8>>>;

fn restore(dir: &Path, backup: &Path) -> Result<RestoreReport, StoreError> {
    block_on(
        RestoreService::new(DataDir::new(dir))
            .with_process("cli", "test")
            .with_clock(Arc::new(|| 1_700_000_000_000))
            .restore(backup.to_path_buf()),
    )
}

fn create_fresh(dir: &Path) -> Result<(), StoreError> {
    block_on(Store::create_fresh(options(dir))).map(|_| ())
}

/// The world of `build_world` with `chess.db` truncated to zero bytes beside `wal`, if given.
fn zero_world(dir: &Path, wal: Option<&[u8]>) -> PathBuf {
    let backup = build_world(dir);
    let _ = fs::remove_file(dir.join("chess.db-shm"));
    let _ = fs::remove_file(dir.join("chess.db-wal"));
    fs::write(dir.join("chess.db"), b"").unwrap();
    if let Some(wal) = wal {
        fs::write(dir.join("chess.db-wal"), wal).unwrap();
    }
    backup
}

/// A directory with no provenance trace: a zero-length `chess.db` and a `-wal`.
fn bare(dir: &Path, wal: &[u8]) {
    fs::write(dir.join("chess.db"), b"").unwrap();
    fs::write(dir.join("chess.db-wal"), wal).unwrap();
}

/// Every path below `root` with its bytes (`None` for a directory).
fn tree(root: &Path) -> Tree {
    let mut out = BTreeMap::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let rel = path
                .strip_prefix(root)
                .unwrap()
                .to_string_lossy()
                .into_owned();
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

fn assert_unchanged(root: &Path, before: &Tree, what: &str) {
    let now = tree(root);
    let differ: Vec<&String> = before
        .keys()
        .chain(now.keys())
        .filter(|k| before.get(*k) != now.get(*k))
        .collect();
    assert!(differ.is_empty(), "{what}: changed {differ:?}");
}

/// Runs `action` while `path` has `mode`, then gives the owner read and write back.
fn with_mode<T>(path: &Path, mode: u32, action: impl FnOnce() -> T) -> T {
    fs::set_permissions(path, Permissions::from_mode(mode)).unwrap();
    let denied = OpenOptions::new()
        .read(true)
        .write(true)
        .open(path)
        .map(|_| ())
        .map_err(|e| e.kind());
    assert_eq!(
        denied,
        Err(io::ErrorKind::PermissionDenied),
        "fixture: mode {mode:o} must deny the open (do not run as root)"
    );
    let out = action();
    fs::set_permissions(path, Permissions::from_mode(0o600)).unwrap();
    out
}

/// The error a SQLite open of a file it may not read gives, as before `.3.143`.
fn assert_cannot_open<T: std::fmt::Debug>(result: &Result<T, StoreError>, what: &str) {
    assert!(
        matches!(
            result,
            Err(StoreError::Unavailable {
                cause: UnavailableCause::Io(io::ErrorKind::Other)
            })
        ),
        "{what}: {result:?}"
    );
}

#[test]
fn restore_over_an_unreadable_zero_length_database_is_refused_and_changes_nothing() {
    let mut forms: Vec<(&str, Option<Vec<u8>>)> =
        wal_forms().into_iter().map(|(l, w)| (l, Some(w))).collect();
    forms.push(("no wal", None));
    for (label, wal) in forms {
        let dir = TempDir::new().unwrap();
        let backup = zero_world(dir.path(), wal.as_deref());
        let before = tree(dir.path());
        let result = with_mode(&dir.path().join("chess.db"), 0o000, || {
            restore(dir.path(), &backup)
        });
        assert_cannot_open(&result, label);
        assert_unchanged(dir.path(), &before, label);
    }
}

/// The earlier check only read `chess.db`, so a file that is merely read-only does not refuse.
#[test]
fn restore_over_a_read_only_zero_length_database_succeeds_and_keeps_the_wal() {
    for (label, wal) in wal_forms() {
        let dir = TempDir::new().unwrap();
        let backup = zero_world(dir.path(), Some(&wal));
        let db = dir.path().join("chess.db");
        fs::set_permissions(&db, Permissions::from_mode(0o400)).unwrap();
        let report = restore(dir.path(), &backup).unwrap_or_else(|e| panic!("{label}: {e:?}"));
        let mut aside_wal = report.aside.unwrap().into_os_string();
        aside_wal.push("-wal");
        assert_eq!(fs::read(PathBuf::from(aside_wal)).unwrap(), wal, "{label}");
    }
}

#[test]
fn an_unreadable_zero_length_backup_source_is_unavailable_and_changes_nothing() {
    for (label, wal) in wal_forms() {
        for linked in [false, true] {
            let what = format!("{label} symlink={linked}");
            let dir = TempDir::new().unwrap();
            zero_world(dir.path(), Some(&wal));
            let source = dir.path().join("backups/zero.db");
            fs::write(&source, b"").unwrap();
            fs::write(dir.path().join("backups/zero.db-wal"), &wal).unwrap();
            let given = if linked {
                let link = dir.path().join("given.db");
                symlink(&source, &link).unwrap();
                link
            } else {
                source.clone()
            };
            let before = tree(dir.path());
            let result = with_mode(&source, 0o000, || restore(dir.path(), &given));
            assert_cannot_open(&result, &what);
            assert_unchanged(dir.path(), &before, &what);
        }
    }
}

/// Start fresh refused this state before ruling A; it still does when it could not finish.
#[test]
fn start_fresh_refuses_a_zero_length_database_it_may_not_open_and_moves_nothing() {
    for (label, wal) in wal_forms() {
        for mode in [0o000, 0o400, 0o200] {
            for full in [false, true] {
                let what = format!("{label} mode={mode:o} full={full}");
                let dir = TempDir::new().unwrap();
                if full {
                    zero_world(dir.path(), Some(&wal));
                } else {
                    bare(dir.path(), &wal);
                }
                let before = tree(dir.path());
                let db = dir.path().join("chess.db");
                fs::set_permissions(&db, Permissions::from_mode(mode)).unwrap();
                let result = create_fresh(dir.path());
                fs::set_permissions(&db, Permissions::from_mode(0o600)).unwrap();
                assert!(
                    matches!(result, Err(StoreError::StoreExists)),
                    "{what}: {result:?}"
                );
                assert_unchanged(dir.path(), &before, &what);
            }
        }
    }
}

/// A live `chess.db` that is a symlink to an empty file in another directory, with a `-wal` of
/// real committed frames beside the target and `alias` (if any) beside the link.
fn linked_world(dir: &Path, elsewhere: &Path, alias: Option<&[u8]>) -> (PathBuf, PathBuf, Vec<u8>) {
    let (_, frames) = real_wal_pair();
    let backup = zero_world(dir, alias);
    fs::remove_file(dir.join("chess.db")).unwrap();
    let target = elsewhere.join("target.db");
    fs::write(&target, b"").unwrap();
    let target_wal = elsewhere.join("target.db-wal");
    fs::write(&target_wal, &frames).unwrap();
    symlink(&target, dir.join("chess.db")).unwrap();
    (backup, target_wal, frames)
}

fn alias_forms() -> Vec<(&'static str, Option<Vec<u8>>)> {
    let mut forms: Vec<_> = wal_forms().into_iter().map(|(l, w)| (l, Some(w))).collect();
    forms.push(("no alias wal", None));
    forms
}

/// `chess-a0r.3.143.2`, the half that holds: the `-wal` beside the link is kept, under its own
/// name when the restore fails and under the aside name when it succeeds.
#[test]
fn restore_over_a_symlinked_empty_database_keeps_the_wal_beside_the_link() {
    for (label, alias) in alias_forms() {
        for good in [false, true] {
            let what = format!("{label} good_backup={good}");
            let dir = TempDir::new().unwrap();
            let elsewhere = TempDir::new().unwrap();
            let (backup, _, _) = linked_world(dir.path(), elsewhere.path(), alias.as_deref());
            let given = if good {
                backup
            } else {
                dir.path().join("backups/missing.db")
            };
            let result = restore(dir.path(), &given);
            assert_eq!(result.is_ok(), good, "{what}: {result:?}");
            let kept = match result {
                Ok(report) => {
                    let mut name = report.aside.unwrap().into_os_string();
                    name.push("-wal");
                    PathBuf::from(name)
                }
                Err(_) => dir.path().join("chess.db-wal"),
            };
            assert_eq!(fs::read(kept).ok(), alias, "{what}");
        }
    }
}

/// `chess-a0r.3.143.3`: restore does not give the link to SQLite, so the target and its `-wal` are
/// as before whether it succeeds or fails (this replaces the limitation accepted on `.3.143.2`).
#[test]
fn restore_over_a_symlinked_empty_database_keeps_the_wal_beside_the_target() {
    for (label, alias) in alias_forms() {
        for good in [false, true] {
            let what = format!("{label} good_backup={good}");
            let dir = TempDir::new().unwrap();
            let elsewhere = TempDir::new().unwrap();
            let (backup, _, _) = linked_world(dir.path(), elsewhere.path(), alias.as_deref());
            let given = if good {
                backup
            } else {
                dir.path().join("backups/missing.db")
            };
            let before = tree(dir.path());
            let target_before = tree(elsewhere.path());
            let result = restore(dir.path(), &given);
            assert_eq!(result.is_ok(), good, "{what}: {result:?}");
            assert_unchanged(elsewhere.path(), &target_before, &what);
            match result {
                Ok(report) => {
                    let aside = report.aside.unwrap();
                    assert!(is_link(&aside), "{what}: the link is kept aside");
                    assert!(!is_link(&dir.path().join("chess.db")), "{what}");
                    block_on(Store::open(options(dir.path())))
                        .map(drop)
                        .unwrap_or_else(|e| panic!("{what}: open after restore: {e:?}"));
                    assert_unchanged(elsewhere.path(), &target_before, &what);
                }
                Err(_) => {
                    assert!(is_link(&dir.path().join("chess.db")), "{what}");
                    assert_unchanged(dir.path(), &before, &what);
                }
            }
        }
    }
}

/// As before for a target this process may not read.
#[test]
fn restore_over_a_link_to_an_unreadable_empty_file_is_refused_and_changes_nothing() {
    for (label, alias) in alias_forms() {
        let dir = TempDir::new().unwrap();
        let elsewhere = TempDir::new().unwrap();
        let (backup, _, _) = linked_world(dir.path(), elsewhere.path(), alias.as_deref());
        let before = tree(dir.path());
        let target_before = tree(elsewhere.path());
        let result = with_mode(&elsewhere.path().join("target.db"), 0o000, || {
            restore(dir.path(), &backup)
        });
        assert_cannot_open(&result, label);
        assert_unchanged(dir.path(), &before, label);
        assert_unchanged(elsewhere.path(), &target_before, label);
    }
}

fn is_link(path: &Path) -> bool {
    fs::symlink_metadata(path).unwrap().file_type().is_symlink()
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Dir {
    /// Only the `chess.db` link (and the `-wal` beside it, if any).
    Bare,
    /// Also `store.id`.
    StoreIdOnly,
    /// A whole data directory with provenance traces.
    Full,
}

/// A data directory of the given kind whose `chess.db` is a link to an empty file elsewhere.
fn linked_dir(
    kind: Dir,
    dir: &Path,
    elsewhere: &Path,
    alias: Option<&[u8]>,
    target_wal: bool,
) -> PathBuf {
    let (_, wal, _) = linked_world(dir, elsewhere, alias);
    if !target_wal {
        fs::remove_file(wal).unwrap();
    }
    if kind != Dir::Full {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_str().unwrap().to_owned();
            let keep = name == "chess.db"
                || name == "chess.db-wal"
                || (name == "store.id" && kind == Dir::StoreIdOnly);
            if keep {
                continue;
            }
            if path.is_dir() {
                fs::remove_dir_all(path).unwrap();
            } else {
                fs::remove_file(path).unwrap();
            }
        }
    }
    dir.join("chess.db")
}

/// `chess-a0r.3.143.3` (RV-1): open refuses with `Missing`, and neither directory changes.
#[test]
fn open_refuses_a_symlinked_empty_database_and_changes_nothing() {
    let mut failures = Vec::new();
    for kind in [Dir::Bare, Dir::StoreIdOnly, Dir::Full] {
        for (label, alias) in alias_forms() {
            for target_wal in [true, false] {
                let what = format!("{kind:?} alias={label} target_wal={target_wal}");
                let dir = TempDir::new().unwrap();
                let elsewhere = TempDir::new().unwrap();
                let db = linked_dir(
                    kind,
                    dir.path(),
                    elsewhere.path(),
                    alias.as_deref(),
                    target_wal,
                );
                let before = tree(dir.path());
                let target_before = tree(elsewhere.path());
                let result = block_on(Store::open(options(dir.path()))).map(drop);
                let kept = tree(elsewhere.path()) == target_before;
                let same = tree(dir.path()) == before && is_link(&db);
                if !(matches!(result, Err(StoreError::Missing)) && kept && same) {
                    failures.push(format!(
                        "{what}: {result:?} target unchanged={kept} directory unchanged={same}"
                    ));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// A link to an empty file that may not be read keeps the error SQLite gave, unless a `-wal`
/// beside the link already refuses with `Missing`.
#[test]
fn open_of_a_link_to_an_unreadable_empty_file_keeps_the_earlier_error() {
    for (label, alias) in alias_forms() {
        let dir = TempDir::new().unwrap();
        let elsewhere = TempDir::new().unwrap();
        linked_dir(
            Dir::Full,
            dir.path(),
            elsewhere.path(),
            alias.as_deref(),
            true,
        );
        let before = tree(dir.path());
        let target_before = tree(elsewhere.path());
        let result = with_mode(&elsewhere.path().join("target.db"), 0o000, || {
            block_on(Store::open(options(dir.path()))).map(drop)
        });
        if alias.is_some() {
            assert!(
                matches!(result, Err(StoreError::Missing)),
                "{label}: {result:?}"
            );
        } else {
            assert_cannot_open(&result, label);
        }
        assert_unchanged(dir.path(), &before, label);
        assert_unchanged(elsewhere.path(), &target_before, label);
    }
}

/// `chess-a0r.3.143.2`: start fresh refuses the symlink and touches neither `-wal`.
#[test]
fn start_fresh_refuses_a_symlinked_empty_database_and_keeps_both_wals() {
    for (label, alias) in alias_forms() {
        let dir = TempDir::new().unwrap();
        let elsewhere = TempDir::new().unwrap();
        let (_, target_wal, frames) = linked_world(dir.path(), elsewhere.path(), alias.as_deref());
        let before = tree(dir.path());
        let result = create_fresh(dir.path());
        assert!(
            matches!(result, Err(StoreError::StoreExists)),
            "{label}: {result:?}"
        );
        assert_unchanged(dir.path(), &before, label);
        assert_eq!(fs::read(target_wal).unwrap(), frames, "{label}");
    }
}
