//! Part A of DD-ST-020: the verified copy that the pre-upgrade backup needs (SDD 3.11.8,
//! "Writing a backup" and the dated note of 2026-11-09, D-108). The automatic backup, pruning,
//! the 24 h rule and the collection of `journal/done/` are part C (chess-a0r.3.8) and extend
//! this module; they are not here.

use std::fs::{self, File};
use std::io;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use rusqlite::{Connection, OpenFlags};

use crate::datadir::{create_new_0600, sqlite_path};
use crate::error::BackupCause;
use crate::fault;

const AUTO_BACKUP_INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);
const AUTO_BACKUP_KEEP: usize = 3;

/// Runs the internal automatic-backup policy (DD-ST-020, D-35). A verified copy of any kind
/// younger than 24 hours satisfies the cadence. The automatic namespace is the only one this
/// function prunes; pre-upgrade and pre-import files are never removed here.
pub(crate) fn maybe_auto_backup(data: &crate::datadir::DataDir) -> Result<(), BackupCause> {
    let now = SystemTime::now();
    let newest = newest_verified_backup(data);
    let backup = if newest.as_ref().is_some_and(|(_, modified)| {
        now.duration_since(*modified).unwrap_or_default() < AUTO_BACKUP_INTERVAL
    }) {
        newest.map(|(path, _)| path)
    } else {
        let db_dir = data.backups_dir();
        fs::create_dir_all(&db_dir).map_err(|e| BackupCause::Io(e.kind()))?;
        let stamp = now
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis();
        let target = db_dir.join(format!("chess-{stamp:020}.db"));
        // `VACUUM INTO` writes only the destination, but SQLite rejects the statement on a
        // query-only/read-only handle. Use a separate connection to the source database; it
        // does not participate in the store's write thread or run any source mutation.
        let source = Connection::open_with_flags(
            sqlite_path(&data.db_path()),
            OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )
        .map_err(|_| BackupCause::CopyFailed)?;
        source
            .busy_timeout(Duration::from_secs(5))
            .map_err(|_| BackupCause::CopyFailed)?;
        write_verified_copy(&source, &target)?;
        fault::check("backup.after_copy", &target).map_err(|e| BackupCause::Io(e.kind()))?;
        Some(target)
    };
    prune_automatic_backups(&data.backups_dir())?;
    if let Some(backup) = backup {
        collect_done_journals(data, &backup);
    }
    Ok(())
}

fn candidate_backups(data: &crate::datadir::DataDir) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    if let Ok(entries) = fs::read_dir(data.backups_dir()) {
        paths.extend(entries.flatten().filter_map(|entry| {
            let path = entry.path();
            let name = entry.file_name();
            (name.to_string_lossy().starts_with("chess-")
                && path.extension().is_some_and(|ext| ext == "db"))
            .then_some(path)
        }));
    }
    if let Ok(entries) = fs::read_dir(data.root()) {
        paths.extend(entries.flatten().filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            (name.starts_with("chess.db.bak-v") || name.starts_with("chess.db.pre-import-"))
                .then_some(entry.path())
        }));
    }
    paths
}

fn newest_verified_backup(data: &crate::datadir::DataDir) -> Option<(PathBuf, SystemTime)> {
    let latest = crate::migrate::Migrator::embedded().latest();
    candidate_backups(data)
        .into_iter()
        .filter_map(|path| {
            let modified = fs::metadata(&path).ok()?.modified().ok()?;
            let conn =
                Connection::open_with_flags(sqlite_path(&path), OpenFlags::SQLITE_OPEN_READ_ONLY)
                    .ok()?;
            if !is_supported_store_schema(&conn, latest) {
                return None;
            }
            let quick_check: String = conn
                .pragma_query_value(None, "quick_check", |row| row.get(0))
                .ok()?;
            (quick_check == "ok").then_some((path, modified))
        })
        .max_by_key(|(_, modified)| *modified)
}

/// A cadence candidate must be a schema version this build can restore, not merely any valid
/// SQLite file. Versioned older store backups remain eligible for the restore migration path.
fn is_supported_store_schema(conn: &Connection, latest: u32) -> bool {
    let version: i64 = match conn.pragma_query_value(None, "user_version", |row| row.get(0)) {
        Ok(version) => version,
        Err(_) => return false,
    };
    if version <= 0 || version > i64::from(latest) {
        return false;
    }
    let core_tables: i64 = match conn.query_row(
        "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name IN ('player','game')",
        [],
        |row| row.get(0),
    ) {
        Ok(count) => count,
        Err(_) => return false,
    };
    core_tables == 2
}

fn prune_automatic_backups(dir: &Path) -> Result<(), BackupCause> {
    let mut paths: Vec<_> = fs::read_dir(dir)
        .map_err(|e| BackupCause::Io(e.kind()))?
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name();
            (name.to_string_lossy().starts_with("chess-")
                && entry.path().extension().is_some_and(|ext| ext == "db"))
            .then_some(entry.path())
        })
        .collect();
    paths.sort_by_key(|path| {
        fs::metadata(path)
            .and_then(|meta| meta.modified())
            .unwrap_or(UNIX_EPOCH)
    });
    let excess = paths.len().saturating_sub(AUTO_BACKUP_KEEP);
    for path in paths.into_iter().take(excess) {
        fs::remove_file(path).map_err(|e| BackupCause::Io(e.kind()))?;
    }
    Ok(())
}

/// A done journal is redundant only when the freshly verified backup has the same terminal
/// state and sequence. Any uncertainty keeps the journal. This is intentionally best effort:
/// collection failure never invalidates a completed backup.
fn collect_done_journals(data: &crate::datadir::DataDir, backup: &Path) {
    let Ok(store_id) = data.read_store_id() else {
        return;
    };
    let Some(store_id) = store_id else { return };
    let Ok(db) = Connection::open_with_flags(sqlite_path(backup), OpenFlags::SQLITE_OPEN_READ_ONLY)
    else {
        return;
    };
    let done = data.journal_done_dir();
    let Ok(entries) = fs::read_dir(&done) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(metadata) = fs::symlink_metadata(&path) else {
            continue;
        };
        if !metadata.file_type().is_file() {
            continue;
        }
        // SDD 3.10.1: a `done/` file beside a different file of the same name in `journal/` is
        // retained. Only an absent live name, or one that is this same file, allows collection.
        match fs::symlink_metadata(data.journal_dir().join(entry.file_name())) {
            Ok(live) if (live.dev(), live.ino()) == (metadata.dev(), metadata.ino()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            _ => continue,
        }
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        let Ok(game) = uuid::Uuid::parse_str(stem) else {
            continue;
        };
        let Ok(scan) = crate::journal::scan_file(&path, game, store_id.store_uuid) else {
            continue;
        };
        let Some(last) = scan.records.last() else {
            continue;
        };
        if !matches!(
            &last.payload,
            crate::journal::Payload::GameEnd(_)
                | crate::journal::Payload::Abort(_)
                | crate::journal::Payload::Voided(_)
        ) {
            continue;
        }
        let matches = db.query_row(
            "SELECT status, journal_seq FROM game WHERE uuid = ?1",
            [game.hyphenated().to_string()],
            |row| Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?)),
        );
        let same_terminal = matches.is_ok_and(|(status, seq)| {
            matches!(status.as_str(), "completed" | "aborted" | "voided")
                && u64::try_from(seq).ok() == Some(last.seq)
        });
        if same_terminal && let Err(error) = fs::remove_file(&path) {
            tracing::warn!(kind = ?error.kind(), "could not collect a backed-up journal");
        }
    }
}

/// The temp-name stem for a pre-upgrade copy (D-108): `chess.db.bak-v<N>` becomes
/// `chess.db.tmp-bak-v<N>`. A name that does not follow that pattern (tests pass other names)
/// gets the suffix `.tmp-bak`. Neither form matches `chess.db.bak-v*`, so a temp file is never
/// taken for a backup.
fn temp_stem(target: &Path) -> Option<String> {
    let name = target.file_name()?.to_str()?;
    Some(if name.contains(".bak-v") {
        name.replacen(".bak-v", ".tmp-bak-v", 1)
    } else {
        format!("{name}.tmp-bak")
    })
}

/// This process's temp name: the stem, `-`, the pid (NF-1, review of store part A rework 1).
/// Two processes that upgrade at the same time each write their own temp file, so neither can
/// destroy the other's attempt; the rename over the target keeps the D-108 semantics.
pub(crate) fn temp_name_for(target: &Path) -> Option<PathBuf> {
    let stem = temp_stem(target)?;
    Some(target.with_file_name(format!("{stem}-{}", std::process::id())))
}

/// Removes temp files that a crash left: the part A name without a pid, and `<stem>-<pid>` of
/// a pid that no longer exists. A temp file of a live process (another upgrader) and this
/// process's own are left to their owner. Errors are ignored: a leftover is clutter, not harm.
fn sweep_stale_temps(target: &Path) {
    let (Some(stem), Some(dir)) = (temp_stem(target), target.parent()) else {
        return;
    };
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let own = std::process::id();
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        let stale = if name == stem {
            true
        } else if let Some(pid) = name
            .strip_prefix(&format!("{stem}-"))
            .and_then(|rest| rest.parse::<u32>().ok())
        {
            pid != own && !crate::proc::pid_alive(pid)
        } else {
            false
        };
        if stale {
            let _ = fs::remove_file(entry.path());
        }
    }
}

/// D-108: replaces `target` with a verified copy of `source`, atomically. Order: remove a stale
/// temp file; write and verify the copy at the temp name (`write_verified_copy`, which syncs
/// the file); `rename` it over `target`; sync the directory. Only the rename touches the old
/// copy, so a failed attempt leaves it byte-identical and removes the temp file. A crash
/// before the rename leaves the old copy and a stale temp file, which the next attempt removes.
pub(crate) fn write_replacing_copy(source: &Connection, target: &Path) -> Result<(), BackupCause> {
    let temp = temp_name_for(target).ok_or(BackupCause::Io(io::ErrorKind::InvalidInput))?;
    sweep_stale_temps(target);
    match fs::remove_file(&temp) {
        Ok(()) => {}
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(BackupCause::Io(e.kind())),
    }
    write_verified_copy(source, &temp)?;
    // Failpoint `backup.before_rename` (D-108, CT-ST-090): a kill here leaves the old copy and a
    // stale temp file. A failure is handled like a failed rename (the temp file is removed).
    if let Err(e) =
        fault::check("backup.before_rename", target).and_then(|()| fs::rename(&temp, target))
    {
        let _ = fs::remove_file(&temp);
        return Err(BackupCause::Io(e.kind()));
    }
    if let Some(dir) = target.parent() {
        fault::sync_dir_named("sync.backup_rename_dir", dir)
            .map_err(|e| BackupCause::Io(e.kind()))?;
    }
    Ok(())
}

/// Writes `VACUUM INTO target` from `source`, then proves the copy: it opens read-only, its
/// `PRAGMA quick_check` is `ok` and its `user_version` equals the source's. The target is created
/// empty with mode `0600` first (`VACUUM INTO` needs a target that is absent or empty) and an
/// existing target is never overwritten. On any failure after creation the partial file is
/// removed. The file and its directory are fully synced before returning.
pub(crate) fn write_verified_copy(source: &Connection, target: &Path) -> Result<(), BackupCause> {
    let safe = sqlite_path(target);
    let target_text = safe
        .to_str()
        .ok_or(BackupCause::Io(io::ErrorKind::InvalidInput))?;
    match create_new_0600(target) {
        Ok(file) => drop(file),
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
            return Err(BackupCause::TargetExists);
        }
        Err(e) => return Err(BackupCause::Io(e.kind())),
    }
    let outcome = copy_and_verify(source, target, target_text);
    if outcome.is_err() {
        // Best effort: a partial file must not be mistaken for a backup.
        let _ = fs::remove_file(target);
    }
    outcome
}

fn copy_and_verify(
    source: &Connection,
    target: &Path,
    target_text: &str,
) -> Result<(), BackupCause> {
    source
        .execute("VACUUM INTO ?1", [target_text])
        .map_err(|_| BackupCause::CopyFailed)?;
    let expected: i64 = source
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .map_err(|_| BackupCause::VerifyFailed)?;
    verify_copy(target, expected)?;
    File::open(target)
        .and_then(|f| fault::sync_file("sync.backup_copy_file", target, &f))
        .map_err(|e| BackupCause::Io(e.kind()))?;
    if let Some(dir) = target.parent() {
        fault::sync_dir_named("sync.backup_copy_dir", dir)
            .map_err(|e| BackupCause::Io(e.kind()))?;
    }
    Ok(())
}

/// The copy opens read-only, its `PRAGMA quick_check` is `ok` and its `user_version` is
/// `expected` (`VACUUM INTO` carries it over).
fn verify_copy(target: &Path, expected: i64) -> Result<(), BackupCause> {
    // Failpoint `backup.verify` (CT-ST-090: "a copy that fails verification (injected)").
    fault::check("backup.verify", target).map_err(|_| BackupCause::VerifyFailed)?;
    let copy = Connection::open_with_flags(sqlite_path(target), OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(|_| BackupCause::VerifyFailed)?;
    let check: String = copy
        .pragma_query_value(None, "quick_check", |row| row.get(0))
        .map_err(|_| BackupCause::VerifyFailed)?;
    let version: i64 = copy
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .map_err(|_| BackupCause::VerifyFailed)?;
    if check == "ok" && version == expected {
        Ok(())
    } else {
        Err(BackupCause::VerifyFailed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    /// The temp file this process uses for `chess.db.bak-v<n>` in `dir`.
    fn temp_in(dir: &TempDir, n: u32) -> PathBuf {
        temp_name_for(&dir.path().join(format!("chess.db.bak-v{n}"))).unwrap()
    }

    /// A pid that existed and is gone.
    fn dead_pid() -> u32 {
        let mut child = std::process::Command::new("true").spawn().unwrap();
        let pid = child.id();
        child.wait().unwrap();
        pid
    }

    fn source_with_version(dir: &TempDir, version: i64) -> Connection {
        let conn = Connection::open(dir.path().join("src.db")).unwrap();
        conn.execute_batch("CREATE TABLE t (x); INSERT INTO t VALUES (1);")
            .unwrap();
        conn.pragma_update(None, "user_version", version).unwrap();
        conn
    }

    fn automatic_fixture() -> (TempDir, crate::datadir::DataDir) {
        let dir = TempDir::new().unwrap();
        let data = crate::datadir::DataDir::new(dir.path());
        data.ensure().unwrap();
        let conn = Connection::open(data.db_path()).unwrap();
        conn.execute_batch(
            "CREATE TABLE t (x); INSERT INTO t VALUES (1); \
             CREATE TABLE player (id INTEGER PRIMARY KEY, uuid TEXT); \
             CREATE TABLE game (id INTEGER PRIMARY KEY, uuid TEXT, status TEXT, journal_seq INTEGER);",
        )
            .unwrap();
        conn.pragma_update(None, "user_version", 1).unwrap();
        drop(conn);
        (dir, data)
    }

    #[test]
    fn automatic_backup_is_verified_and_runs_again_only_after_24_hours() {
        let (_dir, data) = automatic_fixture();
        maybe_auto_backup(&data).unwrap();
        let first = fs::read_dir(data.backups_dir())
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        verify_copy(&first, 1).unwrap();
        maybe_auto_backup(&data).unwrap();
        assert_eq!(
            fs::read_dir(data.backups_dir()).unwrap().count(),
            1,
            "a verified copy younger than 24 h satisfies the cadence"
        );

        let old = SystemTime::now() - AUTO_BACKUP_INTERVAL - Duration::from_secs(1);
        let times = fs::FileTimes::new().set_modified(old);
        File::options()
            .write(true)
            .open(&first)
            .unwrap()
            .set_times(times)
            .unwrap();
        maybe_auto_backup(&data).unwrap();
        assert_eq!(fs::read_dir(data.backups_dir()).unwrap().count(), 2);
    }

    #[test]
    fn an_empty_sqlite_candidate_does_not_satisfy_the_backup_cadence() {
        let (_dir, data) = automatic_fixture();
        let empty = data.backups_dir().join("chess-00000000000000000001.db");
        drop(Connection::open(&empty).unwrap());
        let check = Connection::open_with_flags(&empty, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
        let quick_check: String = check
            .pragma_query_value(None, "quick_check", |row| row.get(0))
            .unwrap();
        assert_eq!(quick_check, "ok");
        assert!(!is_supported_store_schema(
            &check,
            crate::migrate::Migrator::embedded().latest()
        ));
        drop(check);

        maybe_auto_backup(&data).unwrap();

        let (newest, _) = newest_verified_backup(&data).unwrap();
        assert_ne!(
            newest, empty,
            "empty SQLite file was accepted as a fresh backup"
        );
        let verified =
            Connection::open_with_flags(&newest, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
        assert!(is_supported_store_schema(
            &verified,
            crate::migrate::Migrator::embedded().latest()
        ));
    }

    #[test]
    fn an_older_supported_store_schema_remains_backup_eligible() {
        let dir = TempDir::new().unwrap();
        let older = Connection::open(dir.path().join("older.db")).unwrap();
        older
            .execute_batch(
                "CREATE TABLE player (id INTEGER PRIMARY KEY, uuid TEXT); \
                 CREATE TABLE game (id INTEGER PRIMARY KEY, uuid TEXT);",
            )
            .unwrap();
        older.pragma_update(None, "user_version", 1).unwrap();

        assert!(is_supported_store_schema(&older, 2));
    }

    #[test]
    fn automatic_retention_prunes_only_automatic_backups_to_three() {
        let (_dir, data) = automatic_fixture();
        let source = Connection::open(data.db_path()).unwrap();
        for index in 0..4 {
            write_verified_copy(
                &source,
                &data.backups_dir().join(format!("chess-{index:020}.db")),
            )
            .unwrap();
        }
        fs::write(data.root().join("chess.db.bak-v1"), b"preserve").unwrap();
        fs::write(data.root().join("chess.db.pre-import-1"), b"preserve").unwrap();
        maybe_auto_backup(&data).unwrap();
        let names: Vec<_> = fs::read_dir(data.backups_dir())
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names.len(), 3);
        assert!(data.root().join("chess.db.bak-v1").exists());
        assert!(data.root().join("chess.db.pre-import-1").exists());
    }

    /// DD-ST-020: a copy 25 h old no longer satisfies the cadence (the interval is 24 h, not
    /// more), and the pruning keeps the **newest** three, not the oldest.
    #[test]
    fn a_25_hour_old_copy_triggers_a_backup_and_pruning_keeps_the_newest() {
        let (_dir, data) = automatic_fixture();
        let source = Connection::open(data.db_path()).unwrap();
        let day = Duration::from_secs(24 * 60 * 60);
        for index in 0..4u64 {
            let path = data.backups_dir().join(format!("chess-{index:020}.db"));
            write_verified_copy(&source, &path).unwrap();
            // index 3 is 25 h old, index 2 is 2 days old, and so on.
            let age = Duration::from_secs(25 * 60 * 60) + day * u32::try_from(3 - index).unwrap();
            File::options()
                .write(true)
                .open(&path)
                .unwrap()
                .set_times(fs::FileTimes::new().set_modified(SystemTime::now() - age))
                .unwrap();
        }
        maybe_auto_backup(&data).unwrap();
        let mut names: Vec<String> = fs::read_dir(data.backups_dir())
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        assert_eq!(names.len(), 3, "{names:?}");
        assert!(
            !names.contains(&format!("chess-{:020}.db", 0))
                && !names.contains(&format!("chess-{:020}.db", 1)),
            "the two oldest are pruned: {names:?}"
        );
        assert!(names.contains(&format!("chess-{:020}.db", 3)), "{names:?}");
    }

    /// A voided game's done journal is collected like a completed one (Amd 8, SF-06).
    #[test]
    fn a_voided_done_journal_is_collected_when_the_backup_holds_the_void() {
        use crate::journal::format::{
            JournalRecord, Payload, VoidReason, VoidedPayload, encode_header, encode_record,
        };
        use uuid::Uuid;
        let (_dir, data) = automatic_fixture();
        let (game, store) = (Uuid::from_u128(79), Uuid::from_u128(88));
        data.write_store_id(&crate::datadir::StoreId {
            store_uuid: store,
            created_at: 1,
        })
        .unwrap();
        let db = Connection::open(data.db_path()).unwrap();
        db.execute_batch("DROP TABLE t; DROP TABLE game; CREATE TABLE game (uuid TEXT PRIMARY KEY, status TEXT, journal_seq INTEGER);").unwrap();
        db.execute(
            "INSERT INTO game VALUES (?1, 'voided', 1)",
            [game.hyphenated().to_string()],
        )
        .unwrap();
        let backup = data.backups_dir().join("copy.db");
        write_verified_copy(&db, &backup).unwrap();
        let path = data
            .journal_done_dir()
            .join(format!("{}.jnl", game.hyphenated()));
        let mut bytes = encode_header(game, store).to_vec();
        bytes.extend(
            encode_record(&JournalRecord {
                seq: 1,
                wall_ms: 2,
                payload: Payload::Voided(VoidedPayload {
                    reason: VoidReason::Reset,
                    reset_player: None,
                    content_hash: "sha256:v1:v".into(),
                    ended_at: 2,
                }),
            })
            .unwrap(),
        );
        fs::write(&path, bytes).unwrap();
        collect_done_journals(&data, &backup);
        assert!(!path.exists());
    }

    #[test]
    fn done_journal_is_collected_only_when_backup_has_same_terminal_sequence() {
        use crate::journal::format::{
            AbortPayload, JournalRecord, Payload, encode_header, encode_record,
        };
        use uuid::Uuid;

        let (_dir, data) = automatic_fixture();
        let game = Uuid::from_u128(77);
        let store = Uuid::from_u128(88);
        data.write_store_id(&crate::datadir::StoreId {
            store_uuid: store,
            created_at: 1,
        })
        .unwrap();
        let root_db = Connection::open(data.db_path()).unwrap();
        root_db.execute_batch("DROP TABLE t; DROP TABLE game; CREATE TABLE game (uuid TEXT PRIMARY KEY, status TEXT, journal_seq INTEGER);").unwrap();
        root_db
            .execute(
                "INSERT INTO game VALUES (?1, 'aborted', 1)",
                [game.hyphenated().to_string()],
            )
            .unwrap();
        let backup = data.backups_dir().join("copy.db");
        write_verified_copy(&root_db, &backup).unwrap();

        let path = data
            .journal_done_dir()
            .join(format!("{}.jnl", game.hyphenated()));
        let mut bytes = encode_header(game, store).to_vec();
        bytes.extend(
            encode_record(&JournalRecord {
                seq: 1,
                wall_ms: 2,
                payload: Payload::Abort(AbortPayload {
                    ended_at: 2,
                    content_hash: "sha256:v1:test".to_owned(),
                }),
            })
            .unwrap(),
        );
        fs::write(&path, bytes).unwrap();
        collect_done_journals(&data, &backup);
        assert!(!path.exists(), "the matching terminal journal is redundant");

        root_db
            .execute(
                "UPDATE game SET journal_seq = 2 WHERE uuid = ?1",
                [game.hyphenated().to_string()],
            )
            .unwrap();
        let mismatched_backup = data.backups_dir().join("copy-mismatch.db");
        write_verified_copy(&root_db, &mismatched_backup).unwrap();
        let mut bytes = encode_header(game, store).to_vec();
        bytes.extend(
            encode_record(&JournalRecord {
                seq: 1,
                wall_ms: 2,
                payload: Payload::Abort(AbortPayload {
                    ended_at: 2,
                    content_hash: "sha256:v1:test".to_owned(),
                }),
            })
            .unwrap(),
        );
        fs::write(&path, bytes).unwrap();
        collect_done_journals(&data, &mismatched_backup);
        assert!(
            path.exists(),
            "a journal with a sequence not present in the backup is retained"
        );
    }

    /// A data directory whose store holds one aborted game at `journal_seq` 1, with the
    /// matching terminal journal in `done/`.
    fn done_journal_fixture() -> (TempDir, crate::datadir::DataDir, PathBuf) {
        use crate::journal::format::{
            AbortPayload, JournalRecord, Payload, encode_header, encode_record,
        };
        use uuid::Uuid;

        let (dir, data) = automatic_fixture();
        let (game, store) = (Uuid::from_u128(78), Uuid::from_u128(88));
        data.write_store_id(&crate::datadir::StoreId {
            store_uuid: store,
            created_at: 1,
        })
        .unwrap();
        let db = Connection::open(data.db_path()).unwrap();
        db.execute_batch("DROP TABLE t; DROP TABLE game; CREATE TABLE game (uuid TEXT PRIMARY KEY, status TEXT, journal_seq INTEGER);").unwrap();
        db.execute(
            "INSERT INTO game VALUES (?1, 'aborted', 1)",
            [game.hyphenated().to_string()],
        )
        .unwrap();
        let path = data
            .journal_done_dir()
            .join(format!("{}.jnl", game.hyphenated()));
        let mut bytes = encode_header(game, store).to_vec();
        bytes.extend(
            encode_record(&JournalRecord {
                seq: 1,
                wall_ms: 2,
                payload: Payload::Abort(AbortPayload {
                    ended_at: 2,
                    content_hash: "sha256:v1:test".to_owned(),
                }),
            })
            .unwrap(),
        );
        fs::write(&path, bytes).unwrap();
        (dir, data, path)
    }

    /// DD-ST-020 wiring (`.3.167`): the automatic backup itself collects the done journal.
    #[test]
    fn the_automatic_backup_collects_a_done_journal_it_holds() {
        let (_dir, data, done) = done_journal_fixture();
        maybe_auto_backup(&data).unwrap();
        assert!(!done.exists());
    }

    /// SDD 3.10.1 (`.3.166`): a different file of the same name in `journal/` is a name
    /// collision, and the `done/` file is retained alongside it.
    #[test]
    fn a_done_journal_is_retained_beside_a_different_live_file_of_the_same_name() {
        let (_dir, data, done) = done_journal_fixture();
        let live = data
            .journal_done_dir()
            .parent()
            .unwrap()
            .join(done.file_name().unwrap());
        fs::write(&live, b"another file").unwrap();
        let before = fs::read(&done).unwrap();
        maybe_auto_backup(&data).unwrap();
        assert_eq!(fs::read(&done).unwrap(), before);
        assert_eq!(fs::read(&live).unwrap(), b"another file");
    }

    /// One file under both names is not a collision: the redundant `done/` name is collected.
    #[test]
    fn a_done_name_that_is_the_live_file_itself_is_still_collected() {
        let (_dir, data, done) = done_journal_fixture();
        let live = data
            .journal_done_dir()
            .parent()
            .unwrap()
            .join(done.file_name().unwrap());
        fs::hard_link(&done, &live).unwrap();
        maybe_auto_backup(&data).unwrap();
        assert!(!done.exists() && live.exists());
    }

    #[test]
    fn a_good_copy_is_written_0600_and_verified() {
        let dir = TempDir::new().unwrap();
        let source = source_with_version(&dir, 3);
        let target = dir.path().join("copy.db");
        write_verified_copy(&source, &target).unwrap();
        verify_copy(&target, 3).unwrap();
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            fs::metadata(&target).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }

    #[test]
    fn the_temp_name_never_matches_the_backup_pattern() {
        let pid = std::process::id();
        let t = temp_name_for(Path::new("/d/chess.db.bak-v7")).unwrap();
        assert_eq!(t, Path::new(&format!("/d/chess.db.tmp-bak-v7-{pid}")));
        let other = temp_name_for(Path::new("/d/good.bak")).unwrap();
        assert_eq!(other, Path::new(&format!("/d/good.bak.tmp-bak-{pid}")));
        for p in [t, other] {
            assert!(
                !p.file_name()
                    .unwrap()
                    .to_str()
                    .unwrap()
                    .starts_with("chess.db.bak-v")
            );
        }
        assert_eq!(temp_name_for(Path::new("/")), None);
    }

    #[test]
    fn replacing_swaps_in_a_verified_copy_and_leaves_no_temp_file() {
        let dir = TempDir::new().unwrap();
        let source = source_with_version(&dir, 3);
        let target = dir.path().join("chess.db.bak-v3");
        fs::write(&target, b"old copy").unwrap();
        // Stale temps: the part A name, this process's own, and one of a pid that is gone.
        let gone = dead_pid();
        let stale = [
            "chess.db.tmp-bak-v3".to_owned(),
            format!("chess.db.tmp-bak-v3-{}", std::process::id()),
            format!("chess.db.tmp-bak-v3-{gone}"),
        ];
        for name in &stale {
            fs::write(dir.path().join(name), b"stale").unwrap();
        }
        write_replacing_copy(&source, &target).unwrap();
        verify_copy(&target, 3).unwrap();
        for name in &stale {
            assert!(!dir.path().join(name).exists(), "{name}");
        }
    }

    /// NF-1: the temp file of a **live** other process (a concurrent upgrader) is not swept.
    #[test]
    fn a_live_processes_temp_file_is_left_alone() {
        let dir = TempDir::new().unwrap();
        let source = source_with_version(&dir, 3);
        let target = dir.path().join("chess.db.bak-v3");
        let mut other = std::process::Command::new("sleep")
            .arg("60")
            .spawn()
            .unwrap();
        let theirs = dir
            .path()
            .join(format!("chess.db.tmp-bak-v3-{}", other.id()));
        fs::write(&theirs, b"in progress").unwrap();
        write_replacing_copy(&source, &target).unwrap();
        assert_eq!(fs::read(&theirs).unwrap(), b"in progress");
        other.kill().unwrap();
        other.wait().unwrap();
    }

    #[test]
    fn a_failed_replacement_keeps_the_old_copy_byte_identical_and_removes_the_temp() {
        let dir = TempDir::new().unwrap();
        let mut source = source_with_version(&dir, 1);
        let tx = source.transaction().unwrap(); // VACUUM INTO refuses inside a transaction
        let target = dir.path().join("chess.db.bak-v1");
        fs::write(&target, b"last good copy").unwrap();
        assert_eq!(
            write_replacing_copy(&tx, &target),
            Err(BackupCause::CopyFailed)
        );
        assert_eq!(fs::read(&target).unwrap(), b"last good copy");
        assert!(!temp_in(&dir, 1).exists());
    }

    #[test]
    fn a_failed_rename_removes_the_temp_file_and_reports_io() {
        let dir = TempDir::new().unwrap();
        let source = source_with_version(&dir, 1);
        // A non-empty directory at the target: rename of a file onto it fails.
        let target = dir.path().join("chess.db.bak-v1");
        fs::create_dir(&target).unwrap();
        fs::write(target.join("x"), b"x").unwrap();
        assert!(matches!(
            write_replacing_copy(&source, &target),
            Err(BackupCause::Io(_))
        ));
        assert!(!temp_in(&dir, 1).exists());
        assert!(target.join("x").exists());
    }

    #[test]
    fn write_verified_copy_itself_never_overwrites() {
        let dir = TempDir::new().unwrap();
        let source = source_with_version(&dir, 1);
        let target = dir.path().join("copy.db");
        fs::write(&target, b"keep me").unwrap();
        assert_eq!(
            write_verified_copy(&source, &target),
            Err(BackupCause::TargetExists)
        );
        assert_eq!(fs::read(&target).unwrap(), b"keep me");
    }

    #[test]
    fn verification_rejects_a_file_that_is_not_a_database() {
        let dir = TempDir::new().unwrap();
        let target = dir.path().join("junk.db");
        fs::write(&target, vec![0xABu8; 8192]).unwrap();
        assert_eq!(verify_copy(&target, 0), Err(BackupCause::VerifyFailed));
    }

    #[test]
    fn verification_rejects_a_version_mismatch_and_a_missing_file() {
        let dir = TempDir::new().unwrap();
        let source = source_with_version(&dir, 5);
        let target = dir.path().join("copy.db");
        write_verified_copy(&source, &target).unwrap();
        assert_eq!(verify_copy(&target, 4), Err(BackupCause::VerifyFailed));
        assert_eq!(
            verify_copy(&dir.path().join("absent.db"), 5),
            Err(BackupCause::VerifyFailed)
        );
    }

    #[test]
    fn a_failed_copy_removes_the_partial_file() {
        let dir = TempDir::new().unwrap();
        // A source that cannot VACUUM INTO: inside an open transaction (SQLite refuses).
        let mut source = source_with_version(&dir, 1);
        let tx = source.transaction().unwrap();
        let target = dir.path().join("copy.db");
        assert_eq!(
            write_verified_copy(&tx, &target),
            Err(BackupCause::CopyFailed)
        );
        assert!(!target.exists(), "the partial file is removed");
    }
}
