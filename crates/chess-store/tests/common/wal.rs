//! `-wal` fixtures shared by the NF-4 refusal tests and the tests of a zero-length `chess.db`
//! beside a non-empty `-wal` (FIND-CR54-REV-01, FIND-132-1).
#![allow(dead_code, reason = "each test file uses a different subset")]
#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "integration-test helper: aborts a failing fixture"
)]

use std::fs;

use rusqlite::Connection;
use tempfile::TempDir;

/// The `-wal` contents a creator killed during the switch to WAL leaves (package section (a),
/// the Reviewer's states): a bare 32-byte header, real committed frames of a schema that holds
/// no table, and garbage. Returns `(label, wal bytes)`.
pub fn wal_forms() -> Vec<(&'static str, Vec<u8>)> {
    let (_, wal) = real_wal_pair();
    vec![
        ("garbage", b"not a wal, but not empty".to_vec()),
        ("32-byte header", wal[..32].to_vec()),
        ("real frames", wal),
    ]
}

/// A WAL-mode `chess.db` that holds no table and a `-wal` that holds committed frames, copied
/// while the connection is still open (a clean close would checkpoint and delete the WAL).
pub fn real_wal_pair() -> (Vec<u8>, Vec<u8>) {
    let src = TempDir::new().unwrap();
    let c = Connection::open(src.path().join("chess.db")).unwrap();
    c.pragma_update(None, "journal_mode", "WAL").unwrap();
    c.execute_batch("CREATE TABLE x (a); DROP TABLE x;")
        .unwrap();
    let db = fs::read(src.path().join("chess.db")).unwrap();
    let wal = fs::read(src.path().join("chess.db-wal")).unwrap();
    assert!(
        !db.is_empty() && wal.len() > 32,
        "fixture: db and WAL have content"
    );
    (db, wal)
}
