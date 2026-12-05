//! CT-ST-016, extended by D-158 (CR-54; design delta section 10, items 5 to 8 and 7a, 7b):
//! `create_fresh` interrupted at every boundary of the set-aside, by an injected error and by a
//! process kill, with `chess.db` absent, empty, schemaless and zero-length beside a non-empty
//! `-wal` (ruling A for FIND-CR54-REV-01, G2 2026-12-03; its cases T-2 and T-3).
//!
//! At each interrupted state:
//! - while something that marks the earlier store as lost is left, `Store::open` answers
//!   `Missing`, writes nothing, and a retry completes;
//! - once nothing is left, every earlier file is in a `missing-*` folder and the store opens;
//! - a new store never carries the earlier identity;
//! - every earlier file exists exactly once, byte for byte (at its place or in an archive);
//! - once `store.id` has moved, restore is refused and changes nothing.
//!
//! This is process interruption only. It says nothing about power loss or other volumes.
#![cfg(feature = "test-support")]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "integration-test crate: clippy.toml allows these only inside #[test] functions, and the helpers here exist to abort a failing fixture"
)]

mod common;

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File, TryLockError};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use chess_domain::{Matchup, Mode};
use chess_store::fault::FaultPlan;
use chess_store::{
    DataDir, GameImport, ImportPlan, Merge, PlayerImport, RestoreService, SetAside, Store,
    StoreError, StoreId, UnavailableCause,
};
use common::world::{self, append, build_world};
use common::{block_on, child, gid, human, new_game, open_in, options, pid, raw, try_open};
use tempfile::TempDir;
use uuid::Uuid;

const ENV_DIR: &str = "CHESS_STORE_SA_DIR";
const ENV_PLAN: &str = "CHESS_STORE_SA_PLAN";
const EIO: i32 = 5;
const OLD_UUID: u128 = 0x0001_d158;
const POINTS: [&str; 3] = [
    "set_aside.after_reserve",
    "set_aside.after_rename",
    "set_aside.sync",
];

type Manifest = BTreeMap<String, Vec<u8>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Db {
    Absent,
    Empty,
    Schemaless,
    /// Zero-length `chess.db` beside a `-wal` that holds committed frames.
    ZeroWal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Bak,
    TmpBak,
    PreImport,
    PreRestore,
    Restoring,
    Backups,
    Journal,
}

const KINDS: [Kind; 7] = [
    Kind::Bak,
    Kind::TmpBak,
    Kind::PreImport,
    Kind::PreRestore,
    Kind::Restoring,
    Kind::Backups,
    Kind::Journal,
];

#[derive(Debug, Clone, Copy)]
enum Fixture {
    Made(&'static [Kind]),
    /// A store on which a real restore ran, so that the `pre-restore` copies are the product's.
    RealRestore,
}

fn fixtures() -> Vec<Fixture> {
    let mut all: Vec<Fixture> = (0..KINDS.len())
        .map(|i| Fixture::Made(&KINDS[i..=i]))
        .collect();
    all.push(Fixture::Made(&KINDS));
    all.push(Fixture::RealRestore);
    all
}

fn put(root: &Path, name: &str, body: &[u8]) {
    let path = root.join(name);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, body).unwrap();
}

fn set_database(root: &Path, db: Db) {
    let path = root.join("chess.db");
    match db {
        Db::Absent => {}
        Db::Empty => fs::write(path, []).unwrap(),
        Db::Schemaless => {
            let conn = rusqlite::Connection::open(&path).unwrap();
            conn.execute_batch("CREATE TABLE t (v TEXT); DROP TABLE t;")
                .unwrap();
        }
        Db::ZeroWal => {
            fs::write(path, []).unwrap();
            let (_, wal) = common::wal::real_wal_pair();
            fs::write(root.join("chess.db-wal"), wal).unwrap();
        }
    }
}

fn make(root: &Path, db: Db, kinds: &[Kind]) {
    DataDir::new(root)
        .write_store_id(&StoreId {
            store_uuid: Uuid::from_u128(OLD_UUID),
            created_at: 1,
        })
        .unwrap();
    fs::create_dir_all(root.join("journal/done")).unwrap();
    fs::create_dir_all(root.join("backups")).unwrap();
    // pid 1 is always alive, so no open removes this scratch file (OP-W2-3).
    put(root, ".store.id.tmp-1-2", b"id temp");
    put(root, "chess.db.old", b"unnamed copy");
    put(root, "chess.db.restoring-wal", b"stage wal");
    // Beside a present database the sidecars are empty; `Db::ZeroWal` replaces the `-wal` with
    // one that has content.
    let sidecar: &[u8] = if db == Db::Absent { b"sidecar" } else { b"" };
    for suffix in ["-wal", "-shm", "-journal"] {
        put(root, &format!("chess.db{suffix}"), sidecar);
    }
    put(root, "config.toml", b"leave me");
    put(root, "logs/app.log", b"leave me too");
    for kind in kinds {
        match kind {
            Kind::Bak => {
                put(root, "chess.db.bak", b"bak without v");
                put(root, "chess.db.bak-v2", b"upgrade copy");
            }
            Kind::TmpBak => put(root, "chess.db.tmp-bak-v2", b"temp copy"),
            Kind::PreImport => put(root, "chess.db.pre-import-x", b"pre-import"),
            Kind::PreRestore => {
                put(root, "chess.db.pre-restore-7", b"pre-restore");
                put(root, "chess.db.pre-restore-7-wal", b"pre-restore wal");
                put(root, "chess.db.pre-restore-7-shm", b"pre-restore shm");
            }
            Kind::Restoring => put(root, "chess.db.restoring", b"stage"),
            Kind::Backups => put(root, "backups/backup.db", b"backup"),
            Kind::Journal => {
                put(root, "journal/live.jnl", b"live journal");
                put(root, "journal/done/old.jnl", b"done journal");
            }
        }
    }
    set_database(root, db);
}

/// Builds a store, leaves committed frames in its WAL and restores it from a backup: the
/// `chess.db.pre-restore-*` copies with `-wal` and `-shm` are written by the product.
fn restored_world(root: &Path) {
    let backup = build_world(root);
    let conn = raw(root);
    conn.pragma_update(None, "wal_autocheckpoint", 0).unwrap();
    conn.execute_batch("CREATE TABLE left_in_wal (v TEXT);")
        .unwrap();
    // Not closed: a close would checkpoint and remove the WAL.
    std::mem::forget(conn);
    let report = restore(root, &backup).unwrap();
    let aside = report.aside.unwrap();
    for suffix in ["", "-wal", "-shm"] {
        let mut name = aside.clone().into_os_string();
        name.push(suffix);
        assert!(PathBuf::from(name).is_file(), "no pre-restore{suffix}");
    }
}

fn remove_database(root: &Path) {
    for name in ["chess.db", "chess.db-wal", "chess.db-shm"] {
        match fs::remove_file(root.join(name)) {
            Ok(()) => {}
            Err(e) => assert_eq!(e.kind(), std::io::ErrorKind::NotFound),
        }
    }
}

fn build(root: &Path, db: Db, fixture: Fixture) {
    match fixture {
        Fixture::Made(kinds) => make(root, db, kinds),
        Fixture::RealRestore => {
            restored_world(root);
            remove_database(root);
            set_database(root, db);
        }
    }
}

fn walk(root: &Path, dir: &Path, out: &mut Manifest) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            walk(root, &path, out);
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

fn manifest(root: &Path) -> Manifest {
    let mut out = Manifest::new();
    walk(root, root, &mut out);
    out
}

/// A file of the earlier store that the set-aside must move.
fn in_moved_set(rel: &str) -> bool {
    rel != "chess.db" && rel != "config.toml" && !rel.starts_with("logs/")
}

fn archived<'a>(now: &'a Manifest, rel: &str) -> Vec<&'a Vec<u8>> {
    now.iter()
        .filter(|(k, _)| {
            k.split_once('/')
                .is_some_and(|(top, rest)| top.starts_with("missing-") && rest == rel)
        })
        .map(|(_, v)| v)
        .collect()
}

/// Every earlier file exists exactly once with its bytes, at its place or in one archive.
fn assert_preserved(before: &Manifest, now: &Manifest, what: &str) {
    for (rel, bytes) in before.iter().filter(|(rel, _)| in_moved_set(rel)) {
        let mut found = archived(now, rel);
        if now.get(rel) == Some(bytes) {
            found.push(bytes);
        }
        assert_eq!(found, [bytes], "{what}: {rel}");
    }
    for rel in ["config.toml", "logs/app.log"] {
        assert_eq!(now.get(rel), before.get(rel), "{what}: {rel}");
    }
}

fn assert_all_archived(before: &Manifest, now: &Manifest, what: &str) {
    for (rel, bytes) in before.iter().filter(|(rel, _)| in_moved_set(rel)) {
        assert_eq!(archived(now, rel), [bytes], "{what}: {rel} not archived");
    }
}

fn has_file_below(root: &Path, top: &str) -> bool {
    manifest(root)
        .keys()
        .any(|k| k.starts_with(&format!("{top}/")))
}

fn is_provenance(name: &str) -> bool {
    name.starts_with("chess.db.bak")
        || name.starts_with("chess.db.tmp-bak-v")
        || name.starts_with("chess.db.pre-import-")
        || name.starts_with("chess.db.pre-restore-")
        || name == "chess.db.restoring"
}

/// The test's own statement of "something still marks the earlier store as lost".
fn marking_remains(root: &Path, db: Db) -> bool {
    let names: Vec<String> = fs::read_dir(root)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    let content = has_file_below(root, "journal") || has_file_below(root, "backups");
    if db == Db::Absent {
        content
            || names
                .iter()
                .any(|n| n == "store.id" || n.starts_with("chess.db"))
    } else {
        content
            || names.iter().any(|n| is_provenance(n))
            || (db == Db::ZeroWal && names.iter().any(|n| n == "chess.db-wal"))
    }
}

fn identity(root: &Path) -> Uuid {
    DataDir::new(root)
        .read_store_id()
        .unwrap()
        .unwrap()
        .store_uuid
}

fn restore(root: &Path, backup: &Path) -> Result<chess_store::RestoreReport, StoreError> {
    block_on(
        RestoreService::new(DataDir::new(root))
            .with_process("cli", "test")
            .restore(backup.to_path_buf()),
    )
}

fn create_fresh(root: &Path) -> Result<(chess_store::OpenedStore, SetAside), StoreError> {
    block_on(Store::create_fresh(options(root)))
}

struct Backup {
    _dir: TempDir,
    path: PathBuf,
}

fn valid_backup() -> Backup {
    let dir = TempDir::new().unwrap();
    let path = build_world(dir.path());
    Backup { _dir: dir, path }
}

/// Checks one interrupted state and takes it to a completed first launch.
fn check_state(root: &Path, db: Db, before: &Manifest, backup: &Path, what: &str) {
    let old_id = serde_json::from_slice::<StoreId>(&before["store.id"])
        .unwrap()
        .store_uuid;
    let state = manifest(root);
    assert_preserved(before, &state, what);
    if db != Db::Absent {
        assert_eq!(state.get("chess.db"), before.get("chess.db"), "{what}");
    }
    match state.get("store.id") {
        Some(bytes) => assert_eq!(bytes, &before["store.id"], "{what}: new store.id"),
        None => {
            // Delta 10 item 7a: restore on a split state.
            let refused = restore(root, backup);
            assert_eq!(manifest(root), state, "{what}: restore changed files");
            assert!(
                matches!(refused, Err(StoreError::Corrupt)),
                "{what}: {refused:?}"
            );
        }
    }
    if marking_remains(root, db) {
        let opened = try_open(root);
        assert!(
            matches!(opened, Err(StoreError::Missing)),
            "{what}: open gave {:?}",
            opened.map(|o| o.report.first_launch)
        );
        assert_eq!(
            manifest(root),
            state,
            "{what}: a refused open changed files"
        );
        let (opened, aside) = create_fresh(root).unwrap_or_else(|e| panic!("{what}: retry {e:?}"));
        assert!(opened.report.first_launch, "{what}");
        assert_order(&aside, what);
    } else {
        assert_all_archived(before, &state, what);
        let opened = try_open(root).unwrap_or_else(|e| panic!("{what}: open {e:?}"));
        assert!(opened.report.first_launch, "{what}");
    }
    assert_ne!(identity(root), old_id, "{what}: the earlier identity");
    assert_all_archived(before, &manifest(root), what);
}

/// Delta 10 item 6: `store.id` first, then everything that is no provenance trace, then the
/// provenance traces. A `journal` or `backups` folder counts as a trace when it has content.
fn assert_order(aside: &SetAside, what: &str) {
    let ranks: Vec<u8> = aside
        .moved
        .iter()
        .map(|source| {
            let name = source.file_name().unwrap().to_str().unwrap();
            let dest = aside.dir.join(name);
            let provenance = is_provenance(name)
                || ((name == "journal" || name == "backups") && {
                    let mut files = Manifest::new();
                    walk(&dest, &dest, &mut files);
                    !files.is_empty()
                });
            if name == "store.id" {
                0
            } else if provenance {
                2
            } else {
                1
            }
        })
        .collect();
    assert!(ranks.is_sorted(), "{what}: {:?}", aside.moved);
    assert!(ranks.iter().filter(|r| **r == 0).count() <= 1, "{what}");
}

/// The number of times an uninterrupted set-aside of this fixture reaches each failpoint.
fn boundaries(db: Db, fixture: Fixture) -> Vec<(&'static str, u32)> {
    let dir = TempDir::new().unwrap();
    build(dir.path(), db, fixture);
    let before = manifest(dir.path());
    let mut plan = FaultPlan::new();
    for name in POINTS {
        plan = plan.delay(name, Duration::ZERO);
    }
    let guard = plan.install(dir.path()).unwrap();
    let (opened, aside) = create_fresh(dir.path()).unwrap();
    assert!(opened.report.first_launch);
    assert_eq!(aside.moved[0], dir.path().join("store.id"));
    assert_order(&aside, "uninterrupted");
    assert_all_archived(&before, &manifest(dir.path()), "uninterrupted");
    let renames = u32::try_from(aside.moved.len()).unwrap();
    assert_eq!(guard.hits("set_aside.after_reserve"), 1);
    assert_eq!(guard.hits("set_aside.after_rename"), renames);
    // Reservation (1), after store.id, before the first trace and after the last rename (2 each).
    assert_eq!(guard.hits("set_aside.sync"), 7);
    POINTS
        .iter()
        .flat_map(|name| (0..guard.hits(name)).map(move |n| (*name, n)))
        .collect()
}

fn inject(root: &Path, name: &str, skip: u32, what: &str) {
    let guard = FaultPlan::new()
        .errno(name, EIO)
        .skip(skip)
        .install(root)
        .unwrap();
    let result = create_fresh(root);
    assert!(result.is_err(), "{what}: no error");
    assert_eq!(guard.fired(name), 1, "{what}");
}

/// Delta 10 items 5, 7 and 8.
#[test]
fn ct_st_016_d158_an_error_at_every_boundary_leaves_a_safe_state() {
    let backup = valid_backup();
    let mut states = 0;
    for db in [Db::Absent, Db::Empty, Db::Schemaless, Db::ZeroWal] {
        for fixture in fixtures() {
            for (name, n) in boundaries(db, fixture) {
                let what = format!("{db:?} {fixture:?} error {name}@{n}");
                let dir = TempDir::new().unwrap();
                build(dir.path(), db, fixture);
                let before = manifest(dir.path());
                inject(dir.path(), name, n, &what);
                check_state(dir.path(), db, &before, &backup.path, &what);
                states += 1;
            }
        }
    }
    eprintln!("injected-error states checked: {states}");
}

#[test]
fn child_create_fresh_for_kill() {
    let Ok(dir) = std::env::var(ENV_DIR) else {
        return;
    };
    let dir = PathBuf::from(dir);
    let plan = FaultPlan::parse(&std::env::var(ENV_PLAN).unwrap()).unwrap();
    let _guard = plan.install(&dir).unwrap();
    let _ = create_fresh(&dir);
    println!("CHILD SURVIVED");
}

fn kill_at(root: &Path, name: &str, skip: u32, what: &str) {
    let spec = format!("{name}=kill@{skip}");
    let mut spawned = child::spawn(
        "child_create_fresh_for_kill",
        &[(ENV_DIR, root.to_str().unwrap()), (ENV_PLAN, &spec)],
    );
    assert_eq!(
        spawned.killed_at(Duration::from_secs(60)).as_deref(),
        Some(name),
        "{what}"
    );
    spawned.kill();
}

/// Delta 10 item 5, process kill.
#[test]
fn ct_st_016_d158_a_kill_at_every_boundary_leaves_a_safe_state() {
    let backup = valid_backup();
    let mut states = 0;
    for db in [Db::Absent, Db::Empty, Db::ZeroWal] {
        for fixture in fixtures() {
            for (name, n) in boundaries(db, fixture) {
                let what = format!("{db:?} {fixture:?} kill {name}@{n}");
                let dir = TempDir::new().unwrap();
                build(dir.path(), db, fixture);
                let before = manifest(dir.path());
                kill_at(dir.path(), name, n, &what);
                check_state(dir.path(), db, &before, &backup.path, &what);
                states += 1;
            }
        }
    }
    eprintln!("kill states checked: {states}");
}

/// V54-02: a retry that is itself interrupted still preserves everything and can be retried.
#[test]
fn ct_st_016_d158_an_interrupted_retry_can_be_retried() {
    let backup = valid_backup();
    for db in [Db::Absent, Db::Empty, Db::ZeroWal] {
        let fixture = Fixture::Made(&KINDS);
        // The first interruption is right after `store.id`; the retry has one rename less.
        let renames = boundaries(db, fixture)
            .iter()
            .filter(|(name, _)| *name == "set_aside.after_rename")
            .count();
        for second in 0..u32::try_from(renames - 1).unwrap() {
            let what = format!("{db:?} retry interrupted at rename {second}");
            let dir = TempDir::new().unwrap();
            build(dir.path(), db, fixture);
            let before = manifest(dir.path());
            inject(dir.path(), "set_aside.after_rename", 0, &what);
            inject(dir.path(), "set_aside.after_rename", second, &what);
            check_state(dir.path(), db, &before, &backup.path, &what);
        }
    }
}

/// Every path below `root` with its bytes (`None` for a directory), so that an empty folder
/// that was added or removed shows too.
fn tree(root: &Path) -> BTreeMap<String, Option<Vec<u8>>> {
    fn visit(root: &Path, dir: &Path, out: &mut BTreeMap<String, Option<Vec<u8>>>) {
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
                visit(root, &path, out);
            } else {
                out.insert(rel, Some(fs::read(&path).unwrap()));
            }
        }
    }
    let mut out = BTreeMap::new();
    visit(root, root, &mut out);
    out
}

fn top_names(dir: &Path) -> BTreeSet<String> {
    fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect()
}

/// `missing-<UTC date>` for today plus `ahead` days.
fn archive_name(ahead: i64) -> String {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let z = i64::try_from(seconds).unwrap() / 86_400 + ahead + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("missing-{year:04}-{month:02}-{day:02}")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Synced {
    DataDir,
    Archive,
}

/// The three groups of D-158 for `Fixture::Made(&KINDS)`, written out by name.
const GROUPS: [&[&str]; 3] = [
    &["store.id"],
    &[
        ".store.id.tmp-1-2",
        "chess.db-journal",
        "chess.db-shm",
        "chess.db-wal",
        "chess.db.old",
        "chess.db.restoring-wal",
    ],
    &[
        "backups",
        "chess.db.bak",
        "chess.db.bak-v2",
        "chess.db.pre-import-x",
        "chess.db.pre-restore-7",
        "chess.db.pre-restore-7-shm",
        "chess.db.pre-restore-7-wal",
        "chess.db.restoring",
        "chess.db.tmp-bak-v2",
        "journal",
    ],
];

/// D-158 steps 1 to 5: each full sync is of the named directory, in the order "archive, then
/// data directory", and exactly the groups due by then have been renamed. The sync at each
/// position is made to fail. A plan on the archive directory takes the failpoint hits of the
/// archive (the longest matching root wins), so a hit on the data directory's plan is a sync of
/// something else than the archive.
#[test]
fn ct_st_016_d158_each_sync_barrier_is_on_the_named_directory_after_the_named_moves() {
    use Synced::{Archive, DataDir as Data};
    // (directory whose sync fails, its earlier syncs, data-directory and archive syncs reached,
    // groups moved by then)
    let barriers: [(Synced, u32, u32, u32, usize); 7] = [
        (Data, 0, 1, 0, 0),
        (Archive, 0, 1, 1, 1),
        (Data, 1, 2, 1, 1),
        (Archive, 1, 2, 2, 2),
        (Data, 2, 3, 2, 2),
        (Archive, 2, 3, 3, 3),
        (Data, 3, 4, 3, 3),
    ];
    for db in [Db::Absent, Db::Empty, Db::ZeroWal] {
        for (dir_synced, earlier, data_hits, archive_hits, groups) in barriers {
            let what = format!("{db:?} failing {dir_synced:?} sync {earlier}");
            let dir = TempDir::new().unwrap();
            let root = dir.path();
            build(root, db, Fixture::Made(&KINDS));
            let before = top_names(root);
            let plan = |fails: bool| {
                if fails {
                    FaultPlan::new().errno("set_aside.sync", EIO).skip(earlier)
                } else {
                    FaultPlan::new()
                }
            };
            let data_plan = plan(dir_synced == Data).install(root).unwrap();
            // Tomorrow's name as well, in case the UTC date changes during the call.
            let archive_plans = [0, 1].map(|ahead| {
                plan(dir_synced == Archive)
                    .install(&root.join(archive_name(ahead)))
                    .unwrap()
            });
            let result = create_fresh(root);
            assert!(result.is_err(), "{what}: no error");
            let in_archive = |name: &str| archive_plans.iter().map(|p| p.hits(name)).sum::<u32>();
            assert_eq!(
                (
                    data_plan.hits("set_aside.sync"),
                    in_archive("set_aside.sync")
                ),
                (data_hits, archive_hits),
                "{what}: (data directory, archive) syncs reached"
            );
            let archives: Vec<String> = top_names(root)
                .into_iter()
                .filter(|n| n.starts_with("missing-"))
                .collect();
            assert_eq!(archives.len(), 1, "{what}");
            let moved: BTreeSet<String> = GROUPS[..groups]
                .iter()
                .flat_map(|group| group.iter().map(|n| (*n).to_owned()))
                .collect();
            assert_eq!(top_names(&root.join(&archives[0])), moved, "{what}: moved");
            let mut left: BTreeSet<String> = before.difference(&moved).cloned().collect();
            left.insert(archives[0].clone());
            assert_eq!(top_names(root), left, "{what}: left in place");
        }
    }
}

/// The journal locks that `create_fresh` takes are still held at every stage of the set-aside,
/// also after `journal/` has been renamed (the lock follows the file). The child is stopped at a
/// failpoint and the parent tries the lock of each live journal.
#[test]
fn ct_st_016_d158_journal_locks_are_held_until_the_last_rename_is_synced() {
    const LIVE: [&str; 2] = ["live.jnl", "second.jnl"];
    let fixture = Fixture::Made(&KINDS);
    let renames = GROUPS.iter().map(|g| g.len()).sum::<usize>();
    let last_rename = u32::try_from(renames - 1).unwrap();
    for (name, skip, moved) in [
        ("set_aside.after_reserve", 0, false),
        ("set_aside.after_rename", 0, false),
        ("set_aside.after_rename", last_rename, true),
        ("set_aside.sync", 6, true),
    ] {
        let what = format!("{name}@{skip}");
        let dir = TempDir::new().unwrap();
        let root = dir.path();
        build(root, Db::Absent, fixture);
        put(root, "journal/second.jnl", b"second live journal");
        let spec = format!("{name}=kill@{skip}");
        let mut spawned = child::spawn(
            "child_create_fresh_for_kill",
            &[(ENV_DIR, root.to_str().unwrap()), (ENV_PLAN, &spec)],
        );
        assert_eq!(
            spawned.killed_at(Duration::from_secs(60)).as_deref(),
            Some(name),
            "{what}"
        );
        let journal = if moved {
            let archive = top_names(root)
                .into_iter()
                .find(|n| n.starts_with("missing-"))
                .unwrap();
            root.join(archive).join("journal")
        } else {
            root.join("journal")
        };
        let files = LIVE.map(|n| File::open(journal.join(n)).unwrap());
        for (file, n) in files.iter().zip(LIVE) {
            let tried = file.try_lock();
            assert!(
                matches!(tried, Err(TryLockError::WouldBlock)),
                "{what}: {n} is not locked by create_fresh: {tried:?}"
            );
        }
        spawned.kill();
        // The control: it was the child that held them.
        for (file, n) in files.iter().zip(LIVE) {
            file.try_lock()
                .unwrap_or_else(|e| panic!("{what}: {n} after the kill: {e:?}"));
        }
    }
}

/// D-158 step 0: a candidate that cannot be classified stops the call before anything is
/// reserved or moved.
#[test]
fn ct_st_016_d158_a_classification_error_moves_nothing() {
    for unreadable in ["journal/done", "backups"] {
        for db in [Db::Absent, Db::Empty] {
            let what = format!("{db:?} unreadable {unreadable}");
            let dir = TempDir::new().unwrap();
            let root = dir.path();
            build(root, db, Fixture::Made(&[Kind::Bak]));
            let before = tree(root);
            let locked = root.join(unreadable);
            let mode = fs::metadata(&locked).unwrap().permissions();
            fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).unwrap();
            let guard = FaultPlan::new()
                .delay("set_aside.after_reserve", Duration::ZERO)
                .install(root)
                .unwrap();
            let result = create_fresh(root).map(|(_, aside)| aside);
            fs::set_permissions(&locked, mode).unwrap();
            assert!(
                matches!(
                    result,
                    Err(StoreError::Unavailable {
                        cause: UnavailableCause::Permission
                    })
                ),
                "{what}: {result:?}"
            );
            assert_eq!(guard.hits("set_aside.after_reserve"), 0, "{what}");
            assert_eq!(tree(root), before, "{what}: something changed");
        }
    }
}

/// SDD 3.9.1 note 14 item 2 (D-71, D-109): a failed volume probe refuses before anything is
/// moved or reserved; every path and byte is as before.
#[test]
fn ct_st_016_d71_a_failed_volume_probe_refuses_before_anything_moves() {
    const ENOTSUP: i32 = 45;
    for db in [Db::Absent, Db::Empty, Db::Schemaless, Db::ZeroWal] {
        for fixture in fixtures() {
            let what = format!("{db:?} {fixture:?}");
            let dir = TempDir::new().unwrap();
            let root = dir.path();
            build(root, db, fixture);
            let before = tree(root);
            let guard = FaultPlan::new()
                .errno("sync.probe", ENOTSUP)
                .delay("set_aside.after_reserve", Duration::ZERO)
                .install(root)
                .unwrap();
            let result = create_fresh(root).map(|(_, aside)| aside);
            match &result {
                Err(StoreError::DurabilityUnsupported { path, errno }) => {
                    assert_eq!((path.as_path(), *errno), (root, ENOTSUP), "{what}");
                }
                other => panic!("{what}: {other:?}"),
            }
            assert_eq!(guard.fired("sync.probe"), 1, "{what}");
            assert_eq!(guard.hits("set_aside.after_reserve"), 0, "{what}");
            assert_eq!(tree(root), before, "{what}: something changed");
        }
    }
}

/// Delta 10 item 7: each name that the earlier move list missed, alone.
#[test]
fn ct_st_016_d158_each_formerly_missed_name_is_moved() {
    for name in ["chess.db.bak", "chess.db.restoring-shm", "chess.db.old"] {
        for db in [Db::Absent, Db::Empty] {
            let dir = TempDir::new().unwrap();
            put(dir.path(), name, b"earlier data");
            set_database(dir.path(), db);
            let (opened, aside) = create_fresh(dir.path()).unwrap();
            assert!(opened.report.first_launch, "{name} {db:?}");
            assert_eq!(aside.moved, [dir.path().join(name)], "{name} {db:?}");
            assert_eq!(fs::read(aside.dir.join(name)).unwrap(), b"earlier data");
        }
    }
}

/// Delta 10 item 7 (A4b): an empty database beside only the copies of a real restore is not a
/// first launch.
#[test]
fn ct_st_016_d158_only_pre_restore_copies_refuse_the_open_and_are_set_aside() {
    for db in [Db::Absent, Db::Empty] {
        let dir = TempDir::new().unwrap();
        let root = dir.path();
        restored_world(root);
        for entry in fs::read_dir(root).unwrap() {
            let entry = entry.unwrap();
            let name = entry.file_name().into_string().unwrap();
            if name.starts_with("chess.db.pre-restore-") {
                continue;
            }
            if entry.path().is_dir() {
                fs::remove_dir_all(entry.path()).unwrap();
            } else {
                fs::remove_file(entry.path()).unwrap();
            }
        }
        set_database(root, db);
        let before = manifest(root);
        let copies = before.keys().filter(|k| k.contains("pre-restore")).count();
        assert_eq!(copies, 3, "{before:?}");
        assert!(matches!(try_open(root), Err(StoreError::Missing)), "{db:?}");
        assert_eq!(manifest(root), before, "{db:?}");
        let (opened, aside) = create_fresh(root).unwrap();
        assert!(opened.report.first_launch);
        assert_eq!(aside.moved.len(), 3);
        assert_all_archived(&before, &manifest(root), "pre-restore only");
    }
}

fn find_archived_backup(root: &Path) -> PathBuf {
    for entry in fs::read_dir(root).unwrap() {
        let dir = entry.unwrap().path();
        let name = dir.file_name().unwrap().to_str().unwrap();
        if name.starts_with("missing-")
            && let Ok(files) = fs::read_dir(dir.join("backups"))
            && let Some(file) = files.map(|f| f.unwrap().path()).next()
        {
            return file;
        }
    }
    panic!("no archived backup");
}

/// Delta 10 item 7b: while the set-aside is split there is no store to import into; after the
/// retry, rows of the archived backup import into the new store.
#[test]
fn ct_st_016_d158_import_from_the_archived_backup_works_after_the_retry() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    {
        let store = open_in(root).store;
        block_on(store.register_player(human(1, "Ann"))).unwrap();
        block_on(store.register_player(human(2, "Bob"))).unwrap();
        block_on(store.start_game(new_game(
            50,
            pid(1),
            pid(2),
            Matchup::HumanHuman,
            Mode::Strict,
        )))
        .unwrap();
        let writer = store.journal().unwrap().create(&gid(50)).unwrap();
        let records = vec![
            append(&writer, 10_000, world::start(50, 1, 2)),
            append(&writer, 10_001, common::jb::mv(0)),
            append(&writer, 10_002, world::end(9_000_000)),
        ];
        block_on(store.apply_records(gid(50), records)).unwrap();
        writer.close_final().unwrap();
        world::take_backup(root, "chess-00000000000000000001.db");
        block_on(store.deregister_process()).unwrap();
    }
    remove_database(root);
    inject(root, "set_aside.after_rename", 0, "import");
    assert!(matches!(try_open(root), Err(StoreError::Missing)));
    let (opened, _) = create_fresh(root).unwrap();

    let archived_backup = find_archived_backup(root);
    let archived_bytes = fs::read(&archived_backup).unwrap();
    let scratch = TempDir::new().unwrap();
    fs::copy(&archived_backup, scratch.path().join("chess.db")).unwrap();
    let source = open_in(scratch.path()).store;
    let snapshot = block_on(source.export_snapshot(Duration::from_secs(2))).unwrap();
    let ratings = snapshot.ratings().unwrap();
    let preferences = snapshot.preferences().unwrap();
    let plan = ImportPlan {
        players: snapshot
            .players()
            .unwrap()
            .into_iter()
            .map(|player| PlayerImport {
                preferences_json: preferences
                    .iter()
                    .find(|p| p.player == player.id)
                    .map(|p| p.json.clone()),
                ratings: ratings
                    .iter()
                    .filter(|r| r.player == player.id)
                    .cloned()
                    .collect(),
                player,
                merge: Merge::Insert,
            })
            .collect(),
        games: snapshot
            .games()
            .unwrap()
            .into_iter()
            .map(|game| GameImport {
                moves: snapshot.moves(game.id).unwrap(),
                evals: snapshot.evals(game.id).unwrap(),
                tags: snapshot.tags(game.id).unwrap(),
                variations: snapshot.variations(game.id).unwrap(),
                game,
                merge: Merge::Insert,
            })
            .collect(),
    };
    let outcome = block_on(opened.store.apply_import(plan)).unwrap();
    assert_eq!((outcome.players_inserted, outcome.games_inserted), (2, 1));
    assert_eq!(block_on(opened.store.game_moves(gid(50))).unwrap().len(), 1);
    assert_eq!(fs::read(&archived_backup).unwrap(), archived_bytes);
}
