//! DD-ST-021 `RestoreService` (SDD 3.9.3 SEQ-ST-03, 3.11.10; architecture 7.6 "Restore"; D-35,
//! D-72, R-19). Restore is a **copy then rename** (DAT-7): a verified backup is copied to
//! `chess.db.restoring`, migrated to this build, brought up to date from every retained journal,
//! verified, and only then swapped in. Every error before the swap leaves `chess.db`, the
//! journals and the backup untouched (the stage file is removed).
//!
//! **Order inside the copy (3.11.10).** (1) Every retained journal (`journal/<uuid>.jnl` and
//! `journal/done/<uuid>.jnl`) is matched to its game by `game_uuid`. A game that is already final
//! in the copy with the same `journal_seq` is skipped (idempotence). A game the copy has is
//! replayed; a game it lacks is created from the `Start` record when both Players exist, else
//! its journal goes to `journal/unrestored/`. The non-terminal records of every journal are
//! applied first, one `apply_records` call per journal. (2) The terminal records (`GameEnd`,
//! `Abort`, `Voided`) are applied one game at a time in ascending `ended_at`, ties by game uuid
//! (D-72), through the same functions as the live finalize, abort and void (UT-ST-082). (3) Only
//! then are the slot rows of the games still in progress inserted; a game that is created here
//! and whose slot another game holds is removed again and its journal goes to `unrestored/`.
//!
//! **Swap (no replace, no unsafe).** `chess.db` and its `-wal`/`-shm` are hard-linked aside as
//! `chess.db.pre-restore-<ms>` (`hard_link` fails on an existing name: the no-replace rule), the
//! directory is synced, the old `-wal`/`-shm` names are removed, the copy is renamed over
//! `chess.db` (atomic) and the directory is synced. The old database is never deleted. The
//! journals of `unrestored/` are moved last, with the same no-replace move.
//!
//! **Precondition.** No `Store` handle of this data directory may be open in this process: an
//! open handle keeps the old file. Other processes are refused (`Exclusive{Restore}`).

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};

use chess_domain::GameId;
use rusqlite::{Connection, OpenFlags};
use uuid::Uuid;

use crate::api::ProcessIdentity;
use crate::datadir::{DataDir, sqlite_path};
use crate::error::{ExclusiveReason, JournalError, StoreError, UnavailableCause, map_io};
use crate::fault;
use crate::journal::files::move_no_replace;
use crate::journal::format::{JournalRecord, Payload};
use crate::journal::reader::scan_file;
use crate::journal::recover::lock_open;
use crate::migrate::Migrator;
use crate::open::open_write_connection;
use crate::proc::pid_alive;
use crate::repo::apply::{self, Continuity};
use crate::repo::restore as sql;
use crate::repo::{coord, invariant};
use crate::store::{WallClock, system_wall_ms};

/// Why a journal was not restored and now lives in `journal/unrestored/` (R-19).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum UnrestoredReason {
    /// Nothing in the file can be read (bad header, bad checksum, newer version).
    Unreadable,
    /// The header names another store.
    ForeignStore,
    /// The copy has no row for the game and the journal does not begin with a `Start`.
    NoStartRecord,
    /// The copy has no row for the game and a Player of the `Start` is not in the copy (the
    /// Player was created after the backup, R-19).
    PlayerMissing,
    /// The slot of one of the Players is held by another game; the game was not restored.
    SlotTaken,
    /// The store refused the records (`InvariantViolated` or `NotFound`: for example a Player
    /// of another kind than the record says, or a void of a settled game).
    Rejected,
}

/// One journal that was not restored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnrestoredJournal {
    pub game: GameId,
    pub reason: UnrestoredReason,
    /// Where the file is now; `None` when the move failed after the swap (the file stays in
    /// place and is named here by `game` only).
    pub moved_to: Option<PathBuf>,
}

/// What a restore did (3.11.10: "games and moves recovered ... and every journal in
/// `unrestored/`").
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RestoreReport {
    /// Games whose row was created from a `Start` record.
    pub games_created: Vec<GameId>,
    /// Games whose journal was applied (created games included), in uuid order.
    pub games_replayed: Vec<GameId>,
    /// Games whose terminal record was applied, in the order it was applied (D-72).
    pub games_finalised: Vec<GameId>,
    /// Games already final in the backup with the same `journal_seq`: nothing to do.
    pub games_skipped: Vec<GameId>,
    /// `MOVE` rows added by the replay (net).
    pub moves_recovered: u64,
    /// Journals that were not restored.
    pub unrestored: Vec<UnrestoredJournal>,
    /// The old `chess.db`, kept; `None` when there was none.
    pub aside: Option<PathBuf>,
    /// The schema version of the backup when this build migrated it.
    pub migrated_from: Option<u32>,
    /// Every directory sync after the swap succeeded. `false` means the swap happened and is
    /// visible, but a power loss right now could still undo it; it is logged, not an error:
    /// nothing after the rename can fail the restore.
    pub directory_synced: bool,
}

/// The restore service (IFP-ST-04). Needs no open `Store`: restore is also the recovery of a
/// store that does not open (architecture 5.5 "recovery mode").
pub struct RestoreService {
    data: DataDir,
    migrator: Migrator,
    me: ProcessIdentity,
    clock: WallClock,
}

impl RestoreService {
    pub fn new(data: DataDir) -> RestoreService {
        RestoreService {
            data,
            migrator: Migrator::embedded(),
            me: ProcessIdentity::current("cli", env!("CARGO_PKG_VERSION")),
            clock: std::sync::Arc::new(system_wall_ms),
        }
    }

    /// Who this process is in the registry; its own row is not "another live process".
    #[must_use]
    pub fn with_process(mut self, kind: &str, build_version: &str) -> RestoreService {
        self.me = ProcessIdentity::current(kind, build_version);
        self
    }

    /// Test support (SDD 3.11.5): other migrations, for CT-ST-081.
    #[must_use]
    pub fn with_migrator(mut self, migrator: Migrator) -> RestoreService {
        self.migrator = migrator;
        self
    }

    #[must_use]
    pub fn with_clock(mut self, clock: WallClock) -> RestoreService {
        self.clock = clock;
        self
    }

    /// Restores `backup` (a verified copy: `backups/chess-*.db`, `chess.db.bak-v<N>` or
    /// `chess.db.pre-import-*`). All or nothing for `chess.db`. Errors: `Exclusive{Restore}`
    /// (another process is live, or a retained journal is locked), `Corrupt` (the backup does
    /// not verify, or the staged copy does not verify), `SchemaTooNew`, `Unavailable`, `Busy`,
    /// `BackupFailed` (the staged copy could not be written), `InvariantViolated` (the rating
    /// invariant of a replayed Player fails).
    pub async fn restore(&self, backup: PathBuf) -> Result<RestoreReport, StoreError> {
        let job = Job {
            data: self.data.clone(),
            migrator: self.migrator.clone(),
            me: self.me.clone(),
            now: (self.clock)(),
        };
        tokio::task::spawn_blocking(move || job.run(&backup))
            .await
            .map_err(|_| StoreError::Internal)?
    }
}

/// A restore in flight: owns nothing but what it was given.
struct Job {
    data: DataDir,
    migrator: Migrator,
    me: ProcessIdentity,
    now: i64,
}

/// The journal of one game and what the replay decided about it.
struct Planned {
    game: GameId,
    path: PathBuf,
    records: Vec<JournalRecord>,
    created: bool,
    /// Index of the first terminal record.
    first_terminal: Option<usize>,
    moves_before: u64,
    /// The journal was refused or removed: no further step touches it.
    out: bool,
}

fn is_terminal(record: &JournalRecord) -> bool {
    matches!(
        record.payload,
        Payload::GameEnd(_) | Payload::Abort(_) | Payload::Voided(_)
    )
}

/// The `ended_at` that orders the finalize of a journal (D-72): the void's when the tail has
/// one (a void supersedes the end), else the first terminal record's.
fn end_key(tail: &[JournalRecord]) -> i64 {
    let ended = |record: &JournalRecord| match &record.payload {
        Payload::GameEnd(p) => Some(p.ended_at),
        Payload::Abort(p) => Some(p.ended_at),
        Payload::Voided(p) => Some(p.ended_at),
        _ => None,
    };
    tail.iter()
        .rev()
        .find(|r| matches!(r.payload, Payload::Voided(_)))
        .and_then(ended)
        .or_else(|| tail.iter().find_map(ended))
        .unwrap_or(i64::MAX)
}

/// A refusal of the records themselves: the journal goes to `unrestored/`. Everything else
/// (busy, unavailable, corrupt) is not about the journal and stops the restore.
fn is_rejection(error: &StoreError) -> bool {
    matches!(
        error,
        StoreError::InvariantViolated | StoreError::NotFound { .. }
    )
}

fn fault_step(name: &'static str, ctx: &Path) -> Result<(), StoreError> {
    fault::check(name, ctx).map_err(|e| map_io(&e))
}

impl Job {
    fn run(&self, backup: &Path) -> Result<RestoreReport, StoreError> {
        self.refuse_other_live_processes()?;
        let store = self.data.read_store_id()?.ok_or(StoreError::Corrupt)?;
        verify_backup(backup)?;
        let staged = self.data.root().join("chess.db.restoring");
        remove_db_files(&staged);
        let result = self.restore_into(backup, &staged, store.store_uuid);
        if result.is_err() {
            // Every pre-rename error: the stage file goes, `chess.db` was never touched. After
            // the swap `staged` no longer exists and this is a no-op.
            remove_db_files(&staged);
        }
        result
    }

    /// SEQ-ST-03 step 1: any other live process refuses the restore. A `chess.db` that cannot
    /// be read (the usual reason to restore) has no registry to consult. A zero-length one, or a
    /// link to one, holds none and is not opened by SQLite, which would delete a non-empty `-wal`
    /// beside the file, even on a read-only open (FIND-132-1, `chess-a0r.3.143.3`). One that this
    /// process may not read still refuses.
    fn refuse_other_live_processes(&self) -> Result<(), StoreError> {
        let db = self.data.db_path();
        if !db.exists() {
            return Ok(());
        }
        if fs::metadata(&db).is_ok_and(|m| is_empty_file(&m)) {
            return require_readable(&db);
        }
        let conn = match Connection::open_with_flags(
            sqlite_path(&db),
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        ) {
            Ok(conn) => conn,
            Err(error) => {
                return match StoreError::from(error) {
                    StoreError::Corrupt => Ok(()),
                    other => Err(other),
                };
            }
        };
        match coord::other_live(&conn, &self.me.owner(), self.now, &pid_alive) {
            Ok(others) if others.is_empty() => Ok(()),
            Ok(_) => Err(StoreError::Exclusive {
                reason: ExclusiveReason::Restore,
            }),
            // The file opens but does not read as a store: the registry cannot be consulted.
            Err(StoreError::Corrupt) => Ok(()),
            Err(other) => Err(other),
        }
    }

    fn restore_into(
        &self,
        backup: &Path,
        staged: &Path,
        store: Uuid,
    ) -> Result<RestoreReport, StoreError> {
        let mut report = RestoreReport {
            directory_synced: true,
            ..RestoreReport::default()
        };
        // Steps 2 and 3 of SEQ-ST-03: copy, then open and migrate (no backup of the copy).
        {
            let source = Connection::open_with_flags(
                sqlite_path(backup),
                OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
            )?;
            crate::backup::write_verified_copy(&source, staged)
                .map_err(|cause| StoreError::BackupFailed { cause })?;
        }
        let mut conn = open_write_connection(staged)?;
        let outcome = self.migrator.upgrade_copy(&mut conn)?;
        if outcome.from != outcome.to {
            report.migrated_from = Some(outcome.from);
        }

        // Retained journals, locked so that no other process appends while we read them.
        let (retained, _locks) = self.lock_retained_journals()?;
        let mut planned = Vec::new();
        for (game, path) in retained {
            self.plan_journal(&conn, game, path, store, &mut planned, &mut report)?;
        }

        // Pass 1: everything before the terminal record of every journal.
        for plan in &mut planned {
            let end = plan.first_terminal.unwrap_or(plan.records.len());
            if end == 0 {
                continue;
            }
            self.apply(&mut conn, plan, 0, end, &mut report)?;
        }
        // Pass 2: the terminal records, ascending `ended_at`, ties by game uuid (D-72).
        let mut order: Vec<(i64, Uuid, usize)> = planned
            .iter()
            .enumerate()
            .filter(|(_, p)| !p.out)
            .filter_map(|(index, p)| {
                let tail = p.records.get(p.first_terminal?..)?;
                Some((end_key(tail), p.game.as_uuid(), index))
            })
            .collect();
        order.sort_unstable();
        let mut finalised = Vec::new();
        for (_, _, index) in order {
            let Some(plan) = planned.get_mut(index) else {
                continue;
            };
            let (from, to) = (plan.first_terminal.unwrap_or(0), plan.records.len());
            if self.apply(&mut conn, plan, from, to, &mut report)? {
                finalised.push(plan.game);
            }
        }
        // Pass 3: slots, last (R-ST-7).
        for plan in &mut planned {
            if plan.out {
                continue;
            }
            let still_open = sql::stored_game(&conn, plan.game.as_uuid())?
                .is_some_and(|stored| !stored.is_final());
            if !still_open {
                continue;
            }
            if let sql::SlotOutcome::Taken { holder, .. } = sql::place_slots(&mut conn, plan.game)?
            {
                tracing::warn!(?holder, "a restored game lost its slot to another game");
                if plan.created {
                    sql::delete_created_game(&mut conn, plan.game)?;
                    report.games_created.retain(|g| *g != plan.game);
                    report.games_replayed.retain(|g| *g != plan.game);
                }
                plan.out = true;
                report.unrestored.push(UnrestoredJournal {
                    game: plan.game,
                    reason: UnrestoredReason::SlotTaken,
                    moved_to: None,
                });
            }
        }
        for plan in planned.iter().filter(|p| !p.out) {
            let after = sql::move_count(&conn, plan.game.as_uuid())?;
            report.moves_recovered += after.saturating_sub(plan.moves_before);
        }
        report.games_finalised = finalised
            .into_iter()
            .filter(|g| !report.unrestored.iter().any(|u| u.game == *g))
            .collect();
        report.games_replayed.sort();

        // The affected Players keep the Elo invariant (ELO-1): a failure refuses the restore.
        let touched: Vec<GameId> = planned.iter().filter(|p| !p.out).map(|p| p.game).collect();
        let players = sql::players_of_games(&conn, &touched)?;
        let violations = invariant::check_rating_invariant(&conn, &players)?;
        if !violations.is_empty() {
            tracing::error!(count = violations.len(), "restore: rating invariant fails");
            return Err(StoreError::InvariantViolated);
        }
        sql::clear_liveness_rows(&conn)?;

        // Kill point: the copy holds every recovered move; `chess.db` is untouched.
        fault_step("restore.after_replay", staged)?;

        // Step 4 of SEQ-ST-03: fsync and quick_check.
        if !sql::foreign_keys_hold(&conn)? || !sql::quick_check_ok(&conn)? {
            return Err(StoreError::Corrupt);
        }
        sql::checkpoint_truncate(&conn)?;
        drop(conn);
        self.sync_and_verify(staged)?;

        // Kill point: the copy is complete and verified; nothing has been swapped.
        fault_step("restore.before_rename", &self.data.db_path())?;
        report.aside = self.swap_in(staged, &mut report.directory_synced)?;

        // After the swap nothing can fail the restore. The journals that were not restored
        // move to `unrestored/`; a move that fails leaves the file where it is.
        for plan in planned.iter().filter(|p| p.out) {
            if let Some(entry) = report.unrestored.iter_mut().find(|u| u.game == plan.game) {
                match self.move_unrestored(&plan.path, plan.game) {
                    Ok(target) => entry.moved_to = Some(target),
                    Err(error) => tracing::warn!(?error, "restore: an unrestored journal stays"),
                }
            }
        }
        Ok(report)
    }

    /// Lists `journal/<uuid>.jnl` and `journal/done/<uuid>.jnl` (the live name wins when both
    /// exist) and takes the lock of every live journal. A held lock is another writer.
    fn lock_retained_journals(&self) -> Result<(BTreeMap<Uuid, PathBuf>, Vec<File>), StoreError> {
        let mut found: BTreeMap<Uuid, (PathBuf, bool)> = BTreeMap::new();
        for (dir, live) in [
            (self.data.journal_done_dir(), false),
            (self.data.journal_dir(), true),
        ] {
            let entries = match fs::read_dir(&dir) {
                Ok(entries) => entries,
                Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
                Err(e) => return Err(map_io(&e)),
            };
            for entry in entries.flatten() {
                let path = entry.path();
                let regular = fs::symlink_metadata(&path).is_ok_and(|m| m.is_file());
                let id = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .and_then(|n| n.strip_suffix(".jnl"))
                    .and_then(|stem| Uuid::try_parse(stem).ok());
                if let (true, Some(id)) = (regular, id) {
                    found.insert(id, (path, live));
                }
            }
        }
        let mut locks = Vec::new();
        let mut paths = BTreeMap::new();
        for (id, (path, live)) in found {
            if live {
                match lock_open(&path) {
                    Ok(Some(file)) => locks.push(file),
                    Ok(None) => continue,
                    Err(JournalError::Locked { .. }) => {
                        return Err(StoreError::Exclusive {
                            reason: ExclusiveReason::Restore,
                        });
                    }
                    Err(_) => {
                        return Err(StoreError::Unavailable {
                            cause: UnavailableCause::Io(io::ErrorKind::Other),
                        });
                    }
                }
            }
            paths.insert(id, path);
        }
        Ok((paths, locks))
    }

    /// Scans one journal and decides: skip, replay, or unrestored (3.11.10 step 1).
    fn plan_journal(
        &self,
        conn: &Connection,
        game: Uuid,
        path: PathBuf,
        store: Uuid,
        planned: &mut Vec<Planned>,
        report: &mut RestoreReport,
    ) -> Result<(), StoreError> {
        let id = GameId::from_uuid(game);
        let unrestored = |reason, report: &mut RestoreReport| {
            report.unrestored.push(UnrestoredJournal {
                game: id,
                reason,
                moved_to: None,
            });
        };
        let scan = match scan_file(&path, game, store) {
            Ok(scan) => scan,
            Err(JournalError::ForeignStore) => {
                unrestored(UnrestoredReason::ForeignStore, report);
                planned.push(out_plan(id, path));
                return Ok(());
            }
            Err(_) => {
                unrestored(UnrestoredReason::Unreadable, report);
                planned.push(out_plan(id, path));
                return Ok(());
            }
        };
        let Some(last) = scan.records.last() else {
            // A header-only journal has nothing to restore and is left where it is.
            return Ok(());
        };
        let stored = sql::stored_game(conn, game)?;
        if let Some(stored) = &stored
            && stored.is_final()
            && u64::try_from(stored.journal_seq).ok() == Some(last.seq)
        {
            report.games_skipped.push(id);
            return Ok(());
        }
        if stored.is_none() {
            let players = match scan.records.first().map(|r| &r.payload) {
                Some(Payload::Start(start)) => [start.white.0, start.black.0],
                _ => {
                    unrestored(UnrestoredReason::NoStartRecord, report);
                    planned.push(out_plan(id, path));
                    return Ok(());
                }
            };
            if !sql::players_exist(conn, &players)? {
                unrestored(UnrestoredReason::PlayerMissing, report);
                planned.push(out_plan(id, path));
                return Ok(());
            }
        }
        planned.push(Planned {
            game: id,
            path,
            first_terminal: scan.records.iter().position(is_terminal),
            moves_before: sql::move_count(conn, game)?,
            created: stored.is_none(),
            records: scan.records,
            out: false,
        });
        Ok(())
    }

    /// Applies `records[from..to]` of the plan in one `apply_records` call. `Ok(true)` when it
    /// committed; `Ok(false)` when the store refused the records (the journal goes to
    /// `unrestored/`); any other error stops the restore.
    fn apply(
        &self,
        conn: &mut Connection,
        plan: &mut Planned,
        from: usize,
        to: usize,
        report: &mut RestoreReport,
    ) -> Result<bool, StoreError> {
        let ctx = self.data.db_path();
        let batch = plan.records.get(from..to).unwrap_or_default();
        match apply::apply_records(conn, plan.game, batch, &ctx, Continuity::Unchecked) {
            Ok(()) => {
                if from == 0 {
                    report.games_replayed.push(plan.game);
                    if plan.created {
                        report.games_created.push(plan.game);
                    }
                }
                Ok(true)
            }
            Err(error) if is_rejection(&error) => {
                tracing::warn!(?error, "restore: the store refused a journal");
                if from == 0 && plan.created {
                    plan.created = false;
                }
                plan.out = true;
                report.games_replayed.retain(|g| *g != plan.game);
                report.games_created.retain(|g| *g != plan.game);
                report.unrestored.push(UnrestoredJournal {
                    game: plan.game,
                    reason: UnrestoredReason::Rejected,
                    moved_to: None,
                });
                Ok(false)
            }
            Err(error) => Err(error),
        }
    }

    /// Syncs the staged file and the directory, then proves the file once more on a fresh
    /// read-only connection: it opens, `quick_check` is `ok`, `user_version` is this build's.
    fn sync_and_verify(&self, staged: &Path) -> Result<(), StoreError> {
        File::open(staged)
            .and_then(|f| fault::sync_file("sync.restore_file", staged, &f))
            .map_err(|e| map_io(&e))?;
        fault::sync_dir_named("sync.restore_dir", self.data.root()).map_err(|e| map_io(&e))?;
        let check = Connection::open_with_flags(
            sqlite_path(staged),
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )?;
        let version = Migrator::read_version(&check)?;
        if version != self.migrator.latest() || !sql::quick_check_ok(&check)? {
            return Err(StoreError::Corrupt);
        }
        drop(check);
        // A read-only open of a WAL database leaves empty `-wal` and `-shm` files that the
        // rename must not carry over to `chess.db`.
        for suffix in ["-wal", "-shm"] {
            let _ = fs::remove_file(with_suffix(staged, suffix));
        }
        Ok(())
    }

    /// The swap (module doc). Returns the name the old database now has. Every error before
    /// the rename leaves `chess.db` as it was and removes the names linked aside (unless the
    /// old `-wal` or `-shm` is already unlinked: then those names hold the only copy and stay).
    /// After the rename nothing fails: a directory sync that fails clears `synced`.
    fn swap_in(&self, staged: &Path, synced: &mut bool) -> Result<Option<PathBuf>, StoreError> {
        let root = self.data.root();
        let db = self.data.db_path();
        let mut aside = None;
        if fs::symlink_metadata(&db).is_ok() {
            // The old database is never opened here: opening a damaged file could run WAL
            // recovery on it (or delete its `-wal`). The three names are linked as they are.
            let mut linked = Vec::new();
            let target = link_aside(root, &db, self.now)?;
            linked.push(target.clone());
            let mut removal_started = false;
            let outcome = self.link_and_clear_wal(&db, &target, &mut linked, &mut removal_started);
            if let Err(error) = outcome {
                // `chess.db` is untouched; the extra names are not needed, unless the removal
                // of the old `-wal` or `-shm` began (then the linked names hold that content).
                if !removal_started {
                    for name in &linked {
                        let _ = fs::remove_file(name);
                    }
                }
                return Err(error);
            }
            aside = Some(target);
        }
        if let Err(error) =
            fault::check("restore.rename_staged", &db).and_then(|()| fs::rename(staged, &db))
        {
            if let Some(old) = aside.as_ref() {
                match self.restore_old_sidecars(&db, old) {
                    Ok(()) => {
                        for suffix in ["-wal", "-shm"] {
                            let _ = fs::remove_file(with_suffix(old, suffix));
                        }
                        let _ = fs::remove_file(old);
                    }
                    Err(rollback_error) => {
                        tracing::error!(
                            ?rollback_error,
                            "restore: failed to restore old sidecars; aside links retained"
                        );
                    }
                }
            }
            return Err(map_io(&error));
        }
        if let Err(error) = fault::sync_dir_named("sync.restore_dir", root) {
            tracing::warn!(kind = ?error.kind(), "restore: the directory sync after the rename failed");
            *synced = false;
        }
        // A kill point only: after the rename nothing can fail the restore.
        if let Err(error) = fault::check("restore.after_rename", &db) {
            tracing::warn!(kind = ?error.kind(), "restore: injected error after the rename ignored");
        }
        Ok(aside)
    }

    /// Links the old `-wal` and `-shm` beside the aside name, syncs, then removes the old
    /// names so that they never meet the new file.
    fn link_and_clear_wal(
        &self,
        db: &Path,
        target: &Path,
        linked: &mut Vec<PathBuf>,
        removal_started: &mut bool,
    ) -> Result<(), StoreError> {
        for suffix in ["-wal", "-shm"] {
            let old = with_suffix(db, suffix);
            if fs::symlink_metadata(&old).is_ok() {
                let name = with_suffix(target, suffix);
                fs::hard_link(&old, &name).map_err(|e| map_io(&e))?;
                linked.push(name);
            }
        }
        fault::sync_dir_named("sync.restore_dir", self.data.root()).map_err(|e| map_io(&e))?;
        fault_step("restore.after_aside", db)?;
        *removal_started = true;
        for (suffix, failpoint) in [
            ("-wal", "restore.unlink_old_wal"),
            ("-shm", "restore.unlink_old_shm"),
        ] {
            let old = with_suffix(db, suffix);
            let result = fault::check(failpoint, &old).and_then(|()| fs::remove_file(&old));
            match result {
                Ok(()) => {}
                Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                Err(e) => {
                    let error = map_io(&e);
                    match self.restore_old_sidecars(db, target) {
                        Ok(()) => *removal_started = false,
                        Err(rollback_error) => tracing::error!(
                            ?rollback_error,
                            "restore: failed to restore old sidecars; aside links retained"
                        ),
                    }
                    return Err(error);
                }
            }
        }
        Ok(())
    }

    /// Recreates any old active sidecar name removed before a failed database rename. The aside
    /// hard links were synced before removal, so they are the source for rollback. If rollback
    /// itself fails, the caller retains those aside links for recovery.
    fn restore_old_sidecars(&self, db: &Path, aside: &Path) -> Result<(), StoreError> {
        for suffix in ["-wal", "-shm"] {
            let old = with_suffix(db, suffix);
            let saved = with_suffix(aside, suffix);
            match fs::symlink_metadata(&saved) {
                Ok(_) => match fs::symlink_metadata(&old) {
                    Ok(_) => {}
                    Err(error) if error.kind() == io::ErrorKind::NotFound => {
                        fs::hard_link(&saved, &old).map_err(|e| map_io(&e))?;
                    }
                    Err(error) => return Err(map_io(&error)),
                },
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => return Err(map_io(&error)),
            }
        }
        fault::sync_dir_named("sync.restore_dir", self.data.root()).map_err(|e| map_io(&e))
    }

    /// `journal/unrestored/<uuid>.jnl`, or `<uuid>.<k>.jnl` when that name is taken. Never
    /// replaces a file; syncs both directories.
    fn move_unrestored(&self, path: &Path, game: GameId) -> Result<PathBuf, StoreError> {
        let dir = self.data.journal_dir().join("unrestored");
        crate::datadir::create_dir_0700(&dir)
            .or_else(|e| {
                if e.kind() == io::ErrorKind::AlreadyExists {
                    Ok(())
                } else {
                    Err(e)
                }
            })
            .map_err(|e| map_io(&e))?;
        let uuid = game.as_uuid().hyphenated();
        for k in 0..1000u32 {
            let name = if k == 0 {
                format!("{uuid}.jnl")
            } else {
                format!("{uuid}.{k}.jnl")
            };
            let target = dir.join(name);
            match move_no_replace(path, &target) {
                Ok(()) => {
                    fault::sync_dir_named("sync.restore_dir", &dir).map_err(|e| map_io(&e))?;
                    if let Some(parent) = path.parent() {
                        fault::sync_dir_named("sync.restore_dir", parent)
                            .map_err(|e| map_io(&e))?;
                    }
                    return Ok(target);
                }
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
                Err(e) => return Err(map_io(&e)),
            }
        }
        Err(StoreError::Internal)
    }
}

fn out_plan(game: GameId, path: PathBuf) -> Planned {
    Planned {
        game,
        path,
        records: Vec::new(),
        created: false,
        first_terminal: None,
        moves_before: 0,
        out: true,
    }
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

/// Hard-links `db` to `chess.db.pre-restore-<ms>` (`.<k>` when that name exists). Never
/// replaces: `hard_link` onto an existing name fails.
fn link_aside(root: &Path, db: &Path, now: i64) -> Result<PathBuf, StoreError> {
    for k in 0..1000u32 {
        let name = if k == 0 {
            format!("chess.db.pre-restore-{now}")
        } else {
            format!("chess.db.pre-restore-{now}.{k}")
        };
        let target = root.join(name);
        match fs::hard_link(db, &target) {
            Ok(()) => return Ok(target),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(map_io(&e)),
        }
    }
    Err(StoreError::Internal)
}

/// A backup must exist, open read-only, be a store (`user_version` at least 1) and pass
/// `quick_check`. A missing file is `Unavailable{Io(NotFound)}`; anything that is not a verified
/// database is `Corrupt`. A readable zero-length file is `Corrupt` without being opened by SQLite,
/// so that a `-wal` beside it survives (FIND-132-1).
fn verify_backup(backup: &Path) -> Result<(), StoreError> {
    let metadata = fs::metadata(backup).map_err(|e| map_io(&e))?;
    if is_empty_file(&metadata) {
        require_readable(backup)?;
        return Err(StoreError::Corrupt);
    }
    let conn = Connection::open_with_flags(
        sqlite_path(backup),
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;
    if Migrator::read_version(&conn)? == 0 || !sql::quick_check_ok(&conn)? {
        return Err(StoreError::Corrupt);
    }
    Ok(())
}

fn is_empty_file(metadata: &fs::Metadata) -> bool {
    metadata.is_file() && metadata.len() == 0
}

/// The refusal a SQLite open gives for a file it may not read (`CannotOpen`), kept for a
/// zero-length file that is not handed to SQLite. A plain open: nothing is read or written.
fn require_readable(path: &Path) -> Result<(), StoreError> {
    fs::File::open(path)
        .map(drop)
        .map_err(|_| StoreError::Unavailable {
            cause: UnavailableCause::Io(io::ErrorKind::Other),
        })
}

/// Removes a database file and its `-wal` and `-shm` (best effort, used for the stage file).
fn remove_db_files(db: &Path) {
    for path in [
        db.to_path_buf(),
        with_suffix(db, "-wal"),
        with_suffix(db, "-shm"),
    ] {
        let _ = fs::remove_file(path);
    }
}
