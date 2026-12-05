//! CT-ST-016: recover a missing store while preserving every applicable provenance trace.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod common;

use std::fs::{self, File};
use std::path::Path;

use chess_store::{Store, StoreError};
use common::{block_on, child, options};
use tempfile::TempDir;

fn current_utc_date() -> String {
    let days = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64
        / 86_400;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + i64::from(m <= 2);
    format!("{year:04}-{m:02}-{d:02}")
}

fn put(root: &Path, name: &str, body: &[u8]) {
    let path = root.join(name);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(path, body).unwrap();
}

#[test]
fn ct_st_016_absent_database_completes_first_launch() {
    let dir = TempDir::new().unwrap();
    let (opened, aside) = block_on(Store::create_fresh(options(dir.path()))).unwrap();
    assert!(opened.report.first_launch);
    assert!(dir.path().join("chess.db").is_file());
    assert!(aside.dir.is_dir());
    assert!(aside.moved.is_empty());
}

#[test]
fn ct_st_016_empty_database_is_left_in_place_and_traces_are_moved_exactly() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    let db = root.join("chess.db");
    fs::write(&db, []).unwrap();
    put(root, "store.id", b"old id");
    put(root, "journal/live.jnl", b"journal");
    put(root, "backups/backup.db", b"backup");
    // Empty SQLite sidecars are benign during an interrupted first creation. Nonempty invalid
    // sidecars are intentionally refused by the SQLite-aware classifier below.
    put(root, "chess.db-wal", b"");
    put(root, "chess.db-shm", b"");
    put(root, "chess.db-journal", b"");
    put(root, "chess.db.restoring", b"restore");
    put(root, "chess.db.bak-v2", b"upgrade backup");
    put(root, "chess.db.tmp-bak-v2", b"temp backup");
    put(root, "chess.db.pre-import-old", b"pre-import");
    put(root, ".store.id.tmp-1-2", b"id temp");
    put(root, "config.toml", b"leave me");

    let (opened, aside) = block_on(Store::create_fresh(options(root))).unwrap();
    assert!(opened.report.first_launch);
    assert!(db.is_file());
    assert!(fs::metadata(&db).unwrap().len() > 0);
    let names: Vec<String> = fs::read_dir(&aside.dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    let mut names = names;
    names.sort();
    assert_eq!(
        names,
        [
            ".store.id.tmp-1-2",
            "backups",
            "chess.db-journal",
            "chess.db-shm",
            "chess.db-wal",
            "chess.db.bak-v2",
            "chess.db.pre-import-old",
            "chess.db.restoring",
            "chess.db.tmp-bak-v2",
            "journal",
            "store.id"
        ]
    );
    assert_eq!(
        fs::read(aside.dir.join("backups/backup.db")).unwrap(),
        b"backup"
    );
    assert_eq!(fs::read(root.join("config.toml")).unwrap(), b"leave me");
    assert_ne!(fs::read(root.join("store.id")).unwrap(), b"old id");
    assert_eq!(fs::read(aside.dir.join("store.id")).unwrap(), b"old id");
    assert!(!root.join("journal/live.jnl").exists());
    assert!(!root.join("backups/backup.db").exists());
}

#[test]
fn ct_st_016_nonzero_schemaless_database_is_accepted() {
    let dir = TempDir::new().unwrap();
    let db = dir.path().join("chess.db");
    let conn = rusqlite::Connection::open(&db).unwrap();
    conn.execute_batch("CREATE TABLE transient_table (value TEXT); DROP TABLE transient_table;")
        .unwrap();
    drop(conn);
    assert!(fs::metadata(&db).unwrap().len() > 0);
    let (opened, _) = block_on(Store::create_fresh(options(dir.path()))).unwrap();
    assert!(opened.report.first_launch);
    assert!(fs::metadata(&db).unwrap().len() > 0);
}

#[test]
fn ct_st_016_refuses_schema_bearing_and_unreadable_databases_without_moving_traces() {
    for unreadable in [false, true] {
        let dir = TempDir::new().unwrap();
        let root = dir.path();
        if unreadable {
            fs::write(root.join("chess.db"), b"not sqlite").unwrap();
        } else {
            let conn = rusqlite::Connection::open(root.join("chess.db")).unwrap();
            conn.execute_batch("CREATE TABLE existing_data (value TEXT);")
                .unwrap();
        }
        put(root, "store.id", b"old id");
        let result = block_on(Store::create_fresh(options(root)));
        assert!(matches!(result, Err(StoreError::StoreExists)));
        assert_eq!(fs::read(root.join("store.id")).unwrap(), b"old id");
        assert_eq!(
            fs::read_dir(root)
                .unwrap()
                .filter_map(Result::ok)
                .filter(|e| e.file_name().to_string_lossy().starts_with("missing-"))
                .count(),
            0
        );
    }
}

const ENV_LOCK_DIR: &str = "CHESS_CREATE_FRESH_LOCK_DIR";

#[test]
fn ct_st_016_child_holds_a_live_journal_lock() {
    let Ok(root) = std::env::var(ENV_LOCK_DIR) else {
        return;
    };
    let file = File::open(Path::new(&root).join("journal/live.jnl")).unwrap();
    file.lock().unwrap();
    println!("CHILD LOCKED");
    child::wait_for_stdin_eof();
}

#[test]
fn ct_st_016_refuses_a_live_journal_lock_without_changing_the_root() {
    refuses_a_live_journal_lock(None);
}

/// T-4 of the ruling proposal for FIND-CR54-REV-01: the same refusal for a zero-length
/// `chess.db` beside a non-empty `-wal`.
#[test]
fn ct_st_016_refuses_a_live_journal_lock_beside_a_zero_length_database_and_wal() {
    for (_, wal) in common::wal::wal_forms() {
        refuses_a_live_journal_lock(Some(&wal));
    }
}

fn refuses_a_live_journal_lock(wal: Option<&[u8]>) {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    fs::write(root.join("chess.db"), []).unwrap();
    put(root, "store.id", b"old store id");
    put(root, "journal/live.jnl", b"live journal bytes");
    if let Some(wal) = wal {
        put(root, "chess.db-wal", wal);
    }

    let mut holder = child::spawn(
        "ct_st_016_child_holds_a_live_journal_lock",
        &[(ENV_LOCK_DIR, root.to_str().unwrap())],
    );
    holder.expect("LOCKED");

    let db_before = fs::read(root.join("chess.db")).unwrap();
    let id_before = fs::read(root.join("store.id")).unwrap();
    let journal_before = fs::read(root.join("journal/live.jnl")).unwrap();
    assert!(matches!(
        block_on(Store::create_fresh(options(root))),
        Err(StoreError::Busy)
    ));
    assert_eq!(fs::read(root.join("chess.db")).unwrap(), db_before);
    assert_eq!(fs::read(root.join("store.id")).unwrap(), id_before);
    assert_eq!(
        fs::read(root.join("journal/live.jnl")).unwrap(),
        journal_before
    );
    assert_eq!(fs::read(root.join("chess.db-wal")).ok().as_deref(), wal);
    assert!(root.join("journal").is_dir());
    assert_eq!(
        fs::read_dir(root)
            .unwrap()
            .filter_map(Result::ok)
            .filter(|entry| entry.file_name().to_string_lossy().starts_with("missing-"))
            .count(),
        0
    );
    assert!(holder.finish().success());
}

#[test]
fn ct_st_016_refuses_committed_schema_in_a_wal_without_changing_database_files() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    let db = root.join("chess.db");
    let conn = rusqlite::Connection::open(&db).unwrap();
    let mode: String = conn
        .pragma_query_value(None, "journal_mode", |row| row.get(0))
        .unwrap();
    assert_eq!(mode.to_lowercase(), "delete");
    conn.pragma_update(None, "journal_mode", "WAL").unwrap();
    let mode: String = conn
        .pragma_query_value(None, "journal_mode", |row| row.get(0))
        .unwrap();
    assert_eq!(mode.to_lowercase(), "wal");
    conn.execute_batch(
        "CREATE TABLE committed_schema (value TEXT NOT NULL); INSERT INTO committed_schema VALUES ('committed');",
    )
    .unwrap();

    let wal = root.join("chess.db-wal");
    let shm = root.join("chess.db-shm");
    assert!(fs::metadata(&wal).unwrap().len() > 0);
    assert!(shm.is_file());
    let db_before = fs::read(&db).unwrap();
    let wal_before = fs::read(&wal).unwrap();
    let shm_before = fs::read(&shm).unwrap();

    assert!(matches!(
        block_on(Store::create_fresh(options(root))),
        Err(StoreError::StoreExists)
    ));
    assert_eq!(fs::read(&db).unwrap(), db_before);
    assert_eq!(fs::read(&wal).unwrap(), wal_before);
    assert_eq!(fs::read(&shm).unwrap(), shm_before);
    assert_eq!(
        fs::read_dir(root)
            .unwrap()
            .filter_map(Result::ok)
            .filter(|entry| entry.file_name().to_string_lossy().starts_with("missing-"))
            .count(),
        0
    );
    drop(conn);
}

#[test]
fn ct_st_016_collision_and_interrupted_partial_set_aside_are_never_reused() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    let date = current_utc_date();
    let occupied = root.join(format!("missing-{date}"));
    fs::create_dir(&occupied).unwrap();
    fs::write(occupied.join("keep"), b"untouched partial prior attempt").unwrap();
    // Model interruption after moving the journal but before the final store.id rename.
    // Retry must allocate a new destination and must not merge.
    put(&occupied, "journal/live.jnl", b"prior moved journal");
    put(root, "store.id", b"id");
    let (opened, aside) = block_on(Store::create_fresh(options(root))).unwrap();
    assert!(opened.report.first_launch);
    assert_eq!(aside.dir, root.join(format!("missing-{date}-2")));
    assert_eq!(
        fs::read(occupied.join("keep")).unwrap(),
        b"untouched partial prior attempt"
    );
    assert_eq!(fs::read(aside.dir.join("store.id")).unwrap(), b"id");
    assert_eq!(
        fs::read(occupied.join("journal/live.jnl")).unwrap(),
        b"prior moved journal"
    );
    assert!(!aside.dir.join("journal").exists());
}
