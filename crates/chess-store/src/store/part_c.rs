//! Part C methods of `Store` (DD-ST-022 `RowIo`, SDD 3.11.9): the export snapshot, the five
//! lookups and `apply_import`. A child module of `store`, like `d3` to `d5`, so that it uses the
//! private write and read helpers.

use std::time::Duration;

use chess_domain::{GameId, PlayerId, RosterSeed};

use super::Store;
use crate::api::{GameRecord, PlayerRecord};
use crate::error::{ExclusiveReason, StoreError};
use crate::journal::LeaseState;
use crate::open::open_read_connection;
use crate::proc::pid_alive;
use crate::repo::{coord, lifecycle::fault_check, rowio};
use crate::rowio::{ExportSnapshot, ImportOutcome, ImportPlan, Merge, utc_stamp};

/// The wait of `apply_import` for the apply backlog before it replays pending journals.
const IMPORT_BARRIER: Duration = Duration::from_secs(5);

impl Store {
    /// A consistent snapshot of the whole store for an export (SDD 3.11.9). It first waits for
    /// the apply backlog (`sync_backlog(barrier)`), so that a record the database was too busy
    /// to take is in the rows: `Busy` when the backlog stays, `GameParked` when a game is
    /// parked (the caller names it in its message). Then it opens its own read connection and
    /// pins a WAL snapshot.
    pub async fn export_snapshot(&self, barrier: Duration) -> Result<ExportSnapshot, StoreError> {
        self.sync_backlog(barrier).await?;
        let db = self.inner.data_dir.db_path();
        tokio::task::spawn_blocking(move || ExportSnapshot::pin(open_read_connection(&db)?))
            .await
            .map_err(|_| StoreError::Internal)?
    }

    /// `apply_import(plan)` (SDD 3.11.9, D-17): refuses with `Exclusive{Import}` when another
    /// process is live; replays pending journals; writes the verified copy
    /// `chess.db.pre-import-<UTC time>`; then one `BEGIN EXCLUSIVE` transaction applies the
    /// plan (see `ImportPlan`) and checks ELO-1 for every affected Player. A game to be
    /// replaced that is open anywhere (its journal lock is held) is skipped and reported. Any
    /// error rolls everything back (`ImportInvariant{check}` for the post-check). The store
    /// must be the only live process: the caller closes its sessions first.
    pub async fn apply_import(&self, plan: ImportPlan) -> Result<ImportOutcome, StoreError> {
        self.refuse_other_live(ExclusiveReason::Import).await?;
        // Pending journals first (architecture 7.4 "Whole database"): the copy and the import
        // see every completed move.
        self.sync_backlog(IMPORT_BARRIER).await?;
        let recovery = crate::journal::recover::startup(self).await;
        tracing::debug!(
            games = recovery.games.len(),
            "import: pending journals replayed"
        );
        let journal = self.journal()?;
        let skip: Vec<GameId> = plan
            .games
            .iter()
            .filter(|g| g.merge == Merge::Replace && journal.probe(&g.game.id) == LeaseState::Held)
            .map(|g| g.game.id)
            .collect();
        let data = self.inner.data_dir.clone();
        let (owner, now) = (self.inner.process.owner(), (self.inner.clock)());
        self.write(move |conn| {
            // The check is made again on the store thread: a peer may have started meanwhile.
            if !coord::other_live(conn, &owner, now, &pid_alive)?.is_empty() {
                return Err(StoreError::Exclusive {
                    reason: ExclusiveReason::Import,
                });
            }
            let db = data.db_path();
            let copy = crate::rowio::write_pre_import_copy(conn, &data, &utc_stamp(now))?;
            fault_check("import.after_pre_import", &db)?;
            let mut outcome = rowio::apply_import(conn, &plan, &skip, &db)?;
            outcome.pre_import_copy = copy;
            Ok(outcome)
        })
        .await
    }

    async fn refuse_other_live(&self, reason: ExclusiveReason) -> Result<(), StoreError> {
        let (owner, now) = (self.inner.process.owner(), (self.inner.clock)());
        self.read(move |conn| {
            if coord::other_live(conn, &owner, now, &pid_alive)?.is_empty() {
                Ok(())
            } else {
                Err(StoreError::Exclusive { reason })
            }
        })
        .await
    }

    // ---- The five lookups of the import preview (SDD 3.11.9) ----

    /// The stored Players with these uuids (ascending by uuid).
    pub async fn find_players_by_uuid(
        &self,
        ids: Vec<PlayerId>,
    ) -> Result<Vec<PlayerRecord>, StoreError> {
        self.read(move |conn| rowio::find_players_by_uuid(conn, &ids))
            .await
    }

    /// The stored computers with these `(roster_seed, roster_index)` keys.
    pub async fn find_computer_by_roster(
        &self,
        keys: Vec<(RosterSeed, u32)>,
    ) -> Result<Vec<PlayerRecord>, StoreError> {
        self.read(move |conn| rowio::find_computer_by_roster(conn, &keys))
            .await
    }

    /// The stored games with these uuids.
    pub async fn find_games_by_uuid(
        &self,
        ids: Vec<GameId>,
    ) -> Result<Vec<GameRecord>, StoreError> {
        self.read(move |conn| rowio::find_games_by_uuid(conn, &ids))
            .await
    }

    /// The stored Players whose name equals one of these exactly (case-sensitive, PLY-6).
    pub async fn find_name_conflicts(
        &self,
        names: Vec<String>,
    ) -> Result<Vec<PlayerRecord>, StoreError> {
        self.read(move |conn| rowio::find_name_conflicts(conn, &names))
            .await
    }

    /// The stored games with these content hashes (D-34, the duplicate check).
    pub async fn find_games_by_content_hash(
        &self,
        hashes: Vec<String>,
    ) -> Result<Vec<GameRecord>, StoreError> {
        self.read(move |conn| rowio::find_games_by_content_hash(conn, &hashes))
            .await
    }
}
