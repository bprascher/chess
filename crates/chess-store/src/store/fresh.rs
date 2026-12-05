//! DD-ST-CreateFreshStore: preserve the old store's provenance before completing first launch.

use std::fs::{self, File};
use std::io;
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use rusqlite::{Connection, OpenFlags};

use super::{OpenedStore, Store, StoreOptions};
use crate::datadir::{DataDir, is_database_name, sqlite_path};
use crate::error::{StoreError, map_io};
use crate::fault;
use crate::open::probe_durability;

/// The unique set-aside location and the root entries renamed into it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetAside {
    pub dir: PathBuf,
    pub moved: Vec<PathBuf>,
}

impl Store {
    /// Sets applicable traces aside and completes first launch. A readable empty/schemaless
    /// database is retained; any schema-bearing or unreadable database is refused. A
    /// zero-length database beside a non-empty `-wal` is retained without SQLite reading it and
    /// the `-wal` is set aside with the other traces; if the database may not be opened it is
    /// refused (store SDD note 37).
    pub async fn create_fresh(
        options: StoreOptions,
    ) -> Result<(OpenedStore, SetAside), StoreError> {
        let data = options.data_dir.clone();
        let set_aside = tokio::task::spawn_blocking(move || prepare_fresh(&data))
            .await
            .map_err(|_| StoreError::Internal)??;
        let opened = Store::open(options).await?;
        Ok((opened, set_aside))
    }
}

fn prepare_fresh(data: &DataDir) -> Result<SetAside, StoreError> {
    data.ensure_root()?;
    check_database(&data.db_path())?;
    // SDD 3.9.1 note 14 item 2 (D-71, D-109): refuse an unsupported volume before anything is
    // locked, reserved or moved. The probe leaves only what `Store::open`'s own probe leaves:
    // its scratch file is created and removed again.
    probe_durability(data)?;
    // Hold every existing journal lock until all names have moved. A momentary probe would
    // leave a window in which an active writer could acquire a lock after the probe and then
    // keep writing through its open descriptor after the journal directory is renamed.
    let _journal_locks = lock_journals(data.root())?;
    let candidates = candidates(data.root())?;
    // D-158: every candidate is classified before the first rename, so a classification error
    // moves nothing.
    let order = SetAsideOrder::classify(data, candidates)?;
    let stamp = crate::rowio::utc_stamp(super::system_wall_ms());
    let date = format!("{}-{}-{}", &stamp[0..4], &stamp[4..6], &stamp[6..8]);
    let root = data.root();
    let target = reserve_destination(root, &date)?;
    fault::check("set_aside.after_reserve", &target).map_err(|e| map_io(&e))?;
    sync(root)?;
    let mut moved = Vec::new();
    // `store.id` first: once it is gone no partial state can open with the earlier identity.
    move_into(&target, order.store_id, &mut moved)?;
    sync(&target)?;
    sync(root)?;
    move_into(&target, order.others, &mut moved)?;
    // This barrier keeps the entries above from reaching the disk after a provenance trace.
    sync(&target)?;
    sync(root)?;
    // Provenance traces last: while one remains, `Store::open` answers `Missing`.
    move_into(&target, order.provenance, &mut moved)?;
    sync(&target)?;
    sync(root)?;
    Ok(SetAside { dir: target, moved })
}

/// The three groups of D-158, in the order they are moved; each group is in path order.
struct SetAsideOrder {
    store_id: Vec<PathBuf>,
    others: Vec<PathBuf>,
    provenance: Vec<PathBuf>,
}

impl SetAsideOrder {
    fn classify(data: &DataDir, mut candidates: Vec<PathBuf>) -> Result<Self, StoreError> {
        candidates.sort();
        let mut order = SetAsideOrder {
            store_id: Vec::new(),
            others: Vec::new(),
            provenance: Vec::new(),
        };
        for path in candidates {
            let name = path.file_name().ok_or(StoreError::Internal)?;
            if name == "store.id" {
                order.store_id.push(path);
            } else if data.is_provenance_trace(&name.to_string_lossy())? {
                order.provenance.push(path);
            } else {
                order.others.push(path);
            }
        }
        Ok(order)
    }
}

fn move_into(
    target: &Path,
    sources: Vec<PathBuf>,
    moved: &mut Vec<PathBuf>,
) -> Result<(), StoreError> {
    for source in sources {
        let name = source.file_name().ok_or(StoreError::Internal)?;
        let dest = target.join(name);
        fs::rename(&source, &dest).map_err(|e| map_io(&e))?;
        fault::check("set_aside.after_rename", &dest).map_err(|e| map_io(&e))?;
        moved.push(source);
    }
    Ok(())
}

fn sync(dir: &Path) -> Result<(), StoreError> {
    fault::sync_dir_named("set_aside.sync", dir).map_err(|e| map_io(&e))
}

fn check_database(path: &Path) -> Result<(), StoreError> {
    match fs::symlink_metadata(path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(map_io(&e)),
        Ok(meta) if !meta.file_type().is_file() => return Err(StoreError::StoreExists),
        Ok(_) => {}
    }
    // SQLite can delete a nonempty WAL beside a zero-length main file even on a read-only open,
    // so that state is accepted without SQLite and without copying anything. The main file holds no
    // bytes, and the set-aside moves the `-wal` whole into the archive. The `-wal` is looked at
    // first: SQLite writes the main file before it creates a WAL `[INF]`, so a length of 0 read
    // afterwards is not a first launch caught half way.
    if sidecar_nonempty(path, "-wal")? && fs::metadata(path).map_err(|e| map_io(&e))?.len() == 0 {
        // First launch will have to open this file for reading and writing. If it may not,
        // refuse as before ruling A, while nothing has moved. A plain open without create or
        // truncate: nothing is read or written.
        return fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(path)
            .map(drop)
            .map_err(|_| StoreError::StoreExists);
    }
    // Probe a private copy. An ordinary read-only SQLite open reads committed WAL frames, but
    // opening the source database may alter the transient `-shm` lock/index bytes. A private
    // copy lets SQLite build/update its WAL index without changing any source sidecar.
    let scratch = ProbeScratch::create().map_err(|e| map_io(&e))?;
    let copy = scratch.0.join("chess.db");
    copy_if_present(path, &copy)?;
    for suffix in ["-wal", "-shm", "-journal"] {
        let source = sidecar_path(path, suffix)?;
        let destination = sidecar_path(&copy, suffix)?;
        copy_if_present(&source, &destination)?;
    }
    // Use SQLite's ordinary read-only view so committed WAL frames participate in the schema
    // and version check. `immutable=1` is not safe here because it deliberately ignores WAL.
    let conn = Connection::open_with_flags(
        sqlite_path(&copy),
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .map_err(|_| StoreError::StoreExists)?;
    let tables: i64 = conn
        .query_row(
            "SELECT count(*) FROM sqlite_master WHERE type IN ('table','index','view','trigger')",
            [],
            |row| row.get(0),
        )
        .map_err(|_| StoreError::StoreExists)?;
    let version: i64 = conn
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .map_err(|_| StoreError::StoreExists)?;
    let check: String = conn
        .pragma_query_value(None, "quick_check", |row| row.get(0))
        .map_err(|_| StoreError::StoreExists)?;
    if tables != 0 || version != 0 || check != "ok" {
        return Err(StoreError::StoreExists);
    }
    Ok(())
}

fn sidecar_path(database: &Path, suffix: &str) -> Result<PathBuf, StoreError> {
    let name = database.file_name().ok_or(StoreError::Internal)?;
    let mut sidecar = name.to_os_string();
    sidecar.push(suffix);
    Ok(database.with_file_name(sidecar))
}

fn sidecar_nonempty(database: &Path, suffix: &str) -> Result<bool, StoreError> {
    let sidecar = sidecar_path(database, suffix)?;
    match fs::metadata(sidecar) {
        Ok(meta) => Ok(meta.len() > 0),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(map_io(&e)),
    }
}

fn copy_if_present(source: &Path, destination: &Path) -> Result<(), StoreError> {
    match fs::copy(source, destination) {
        Ok(_) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(map_io(&e)),
    }
}

struct ProbeScratch(PathBuf);

impl ProbeScratch {
    fn create() -> io::Result<Self> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let base = std::env::temp_dir();
        for _ in 0..16 {
            let path = base.join(format!(
                "chess-create-fresh-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            match fs::DirBuilder::new().mode(0o700).create(&path) {
                Ok(()) => return Ok(ProbeScratch(path)),
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e),
            }
        }
        Err(io::Error::from(io::ErrorKind::AlreadyExists))
    }
}

impl Drop for ProbeScratch {
    fn drop(&mut self) {
        if let Err(e) = fs::remove_dir_all(&self.0) {
            tracing::warn!(kind = ?e.kind(), "create_fresh database probe scratch removal failed");
        }
    }
}

fn lock_journals(root: &Path) -> Result<Vec<File>, StoreError> {
    let journal_dir = root.join("journal");
    let entries = match fs::read_dir(&journal_dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(map_io(&e)),
    };
    let mut paths = entries
        .map(|entry| entry.map(|entry| entry.path()).map_err(|e| map_io(&e)))
        .collect::<Result<Vec<_>, _>>()?;
    paths.sort();

    let mut locks = Vec::new();
    for path in paths {
        if path.extension().is_none_or(|ext| ext != "jnl") {
            continue;
        }
        let metadata = match fs::symlink_metadata(&path) {
            Ok(metadata) => metadata,
            Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
            Err(e) => return Err(map_io(&e)),
        };
        if !metadata.file_type().is_file() {
            return Err(StoreError::Busy);
        }
        let file = match File::open(&path) {
            Ok(file) => file,
            Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
            Err(_) => return Err(StoreError::Busy),
        };
        match file.try_lock() {
            Ok(()) => locks.push(file),
            Err(_) => return Err(StoreError::Busy),
        }
    }
    Ok(locks)
}

fn candidates(root: &Path) -> Result<Vec<PathBuf>, StoreError> {
    let mut found = Vec::new();
    for name in ["store.id", "journal", "backups"] {
        let path = root.join(name);
        match fs::symlink_metadata(&path) {
            Ok(_) => found.push(path),
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(map_io(&e)),
        }
    }
    for entry in fs::read_dir(root).map_err(|e| map_io(&e))? {
        let entry = entry.map_err(|e| map_io(&e))?;
        let name = entry.file_name();
        let name = name.to_string_lossy();
        // D-158: every database name except `chess.db` itself, which stays.
        if name.starts_with(".store.id.tmp-") || (is_database_name(&name) && name != "chess.db") {
            found.push(entry.path());
        }
    }
    Ok(found)
}

fn reserve_destination(root: &Path, date: &str) -> Result<PathBuf, StoreError> {
    for n in 1..u32::MAX {
        let suffix = if n == 1 {
            String::new()
        } else {
            format!("-{n}")
        };
        let target = root.join(format!("missing-{date}{suffix}"));
        let result = fs::DirBuilder::new()
            .mode(crate::datadir::DIR_MODE)
            .create(&target);
        match result {
            Ok(()) => return Ok(target),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(map_io(&e)),
        }
    }
    Err(StoreError::Internal)
}
