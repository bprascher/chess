//! DD-ST-022 `RowIo` (SDD 3.11.9, IFP-ST-05): the typed rows of an export snapshot, the plan of an
//! import, and the five lookups of the preview. Every identity is a `PlayerId` or a `GameId`
//! (TR-3, D-40, UT-ST-038): rows refer to each other by **uuid** and the store maps the uuids to
//! its own row keys inside the transaction. The methods are on `Store` (`store/part_c.rs`); the
//! SQL is in `repo/rowio.rs`.
//!
//! The row types that already exist at the API are reused: `PlayerRecord` (with its computer
//! profile), `GameRecord`, `MoveRow`, `MoveEvalRow` and `VariationRecord`. The new ones are
//! `PreferencesRow`, `RatingRow`, `GameTagRow` and `AppSettingRow`.

use std::path::PathBuf;

use chess_domain::{GameId, PlayerId, Track, WallMs};
use rusqlite::Connection;

use crate::api::{GameRecord, MoveRow, PlayerRecord};
use crate::api_analysis::{MoveEvalRow, VariationRecord};
use crate::error::StoreError;
use crate::repo::rowio as sql;

/// `PREFERENCES`: the JSON text of a Player.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreferencesRow {
    pub player: PlayerId,
    pub json: String,
}

/// `RATING_HISTORY`, in append order. `game` is `None` for a point (the initial point, a reset).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RatingRow {
    pub player: PlayerId,
    pub track: Track,
    pub game: Option<GameId>,
    pub rating_before: i32,
    pub rating_after: i32,
    pub k: i32,
    pub at: WallMs,
}

/// `GAME_TAG`: a PGN tag of a game that no column holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameTagRow {
    pub game: GameId,
    pub name: String,
    pub value: String,
}

/// `APP_SETTING`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppSettingRow {
    pub key: String,
    pub value: String,
}

/// A consistent read of the whole store (a WAL snapshot): every method sees the same committed
/// state however long the caller takes. Rows come in primary-key order, table by table; the
/// per-game tables (`moves`, `evals`, `tags`, `variations`) are read one game at a time, so a
/// caller holds at most one game's rows. Unfinished games, archived Players and the clock
/// checkpoints of unfinished games (in `GameRecord`) are included. `Send`, not `Sync`: use it
/// from one blocking task.
pub struct ExportSnapshot {
    conn: Connection,
}

impl std::fmt::Debug for ExportSnapshot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ExportSnapshot").finish_non_exhaustive()
    }
}

impl ExportSnapshot {
    /// Pins the snapshot: the connection has begun a read transaction and read once.
    pub(crate) fn pin(conn: Connection) -> Result<ExportSnapshot, StoreError> {
        sql::begin_snapshot(&conn)?;
        Ok(ExportSnapshot { conn })
    }

    /// Players (humans and computers, archived included) with their computer profiles.
    pub fn players(&self) -> Result<Vec<PlayerRecord>, StoreError> {
        sql::players(&self.conn)
    }

    pub fn preferences(&self) -> Result<Vec<PreferencesRow>, StoreError> {
        sql::preferences(&self.conn)
    }

    /// Every rating row, all Players and both tracks, in append order.
    pub fn ratings(&self) -> Result<Vec<RatingRow>, StoreError> {
        sql::ratings(&self.conn)
    }

    /// Every game, whatever its status, in primary-key order.
    pub fn games(&self) -> Result<Vec<GameRecord>, StoreError> {
        sql::games(&self.conn)
    }

    pub fn moves(&self, game: GameId) -> Result<Vec<MoveRow>, StoreError> {
        sql::moves(&self.conn, game)
    }

    pub fn evals(&self, game: GameId) -> Result<Vec<MoveEvalRow>, StoreError> {
        sql::evals(&self.conn, game)
    }

    pub fn tags(&self, game: GameId) -> Result<Vec<GameTagRow>, StoreError> {
        sql::tags(&self.conn, game)
    }

    pub fn variations(&self, game: GameId) -> Result<Vec<VariationRecord>, StoreError> {
        sql::variations(&self.conn, game)
    }

    pub fn settings(&self) -> Result<Vec<AppSettingRow>, StoreError> {
        sql::settings(&self.conn)
    }
}

/// What an import does with a row whose uuid the plan names (D-17: the user picked **Replace** or
/// **Keep both** per conflict; "keep both" is an `Insert` of a row the caller gave a new uuid and
/// a suffixed name, so the store never invents an identity).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Merge {
    /// The uuid must not exist yet.
    Insert,
    /// The uuid must exist; its row is replaced, together with the rows that belong to it.
    Replace,
}

/// One Player of an import with everything that belongs to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerImport {
    pub player: PlayerRecord,
    pub preferences_json: Option<String>,
    /// The Player's rating history (both tracks, append order). Every row must name this
    /// Player. A `Replace` deletes the stored history and writes this one.
    pub ratings: Vec<RatingRow>,
    pub merge: Merge,
}

/// One game of an import with its rows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameImport {
    pub game: GameRecord,
    pub moves: Vec<MoveRow>,
    pub evals: Vec<MoveEvalRow>,
    pub tags: Vec<GameTagRow>,
    pub variations: Vec<VariationRecord>,
    pub merge: Merge,
}

/// The plan `apply_import` runs in one transaction. Every uuid it mentions in a game (white,
/// black, `voided_by`, rating rows) must be a Player of the plan or already in the store.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ImportPlan {
    pub players: Vec<PlayerImport>,
    pub games: Vec<GameImport>,
}

/// What `apply_import` did.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ImportOutcome {
    pub players_inserted: u32,
    pub players_replaced: u32,
    pub games_inserted: u32,
    pub games_replaced: u32,
    /// Games to be replaced that are open in a front-end (the journal lock is held): skipped,
    /// the stored game kept (architecture 7.4 point 5).
    pub games_skipped_open: Vec<GameId>,
    /// The verified copy written before the import (`chess.db.pre-import-<UTC time>`).
    pub pre_import_copy: PathBuf,
}

/// `YYYYMMDDTHHMMSSZ` for a Unix time in milliseconds (UTC, proleptic Gregorian; the civil date
/// of a day count by Howard Hinnant's algorithm). A time before 1970 is formatted as 1970.
pub(crate) fn utc_stamp(ms: i64) -> String {
    let secs = ms.max(0) / 1000;
    let (days, rem) = (secs / 86_400, secs % 86_400);
    let (hour, minute, second) = (rem / 3600, rem % 3600 / 60, rem % 60);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}{month:02}{day:02}T{hour:02}{minute:02}{second:02}Z")
}

/// Writes `chess.db.pre-import-<stamp>` (`-<k>` when that name exists) with the verified-copy
/// routine of the backups: a new `0600` file, `VACUUM INTO`, open check, `quick_check`, file and
/// directory synced. A failure is `BackupFailed` (a failed pre-X backup is an error, 3.11.8).
pub(crate) fn write_pre_import_copy(
    conn: &Connection,
    data: &crate::datadir::DataDir,
    stamp: &str,
) -> Result<PathBuf, StoreError> {
    for k in 0..1000u32 {
        let name = if k == 0 {
            format!("chess.db.pre-import-{stamp}")
        } else {
            format!("chess.db.pre-import-{stamp}-{k}")
        };
        let target = data.root().join(name);
        match crate::backup::write_verified_copy(conn, &target) {
            Ok(()) => return Ok(target),
            Err(crate::error::BackupCause::TargetExists) => {}
            Err(cause) => return Err(StoreError::BackupFailed { cause }),
        }
    }
    Err(StoreError::BackupFailed {
        cause: crate::error::BackupCause::TargetExists,
    })
}

#[cfg(test)]
mod tests {
    use super::utc_stamp;

    #[test]
    fn the_utc_stamp_is_the_civil_time() {
        assert_eq!(utc_stamp(0), "19700101T000000Z");
        assert_eq!(utc_stamp(1_000_000_000_000), "20010909T014640Z");
        assert_eq!(
            utc_stamp(1_709_164_800_000),
            "20240229T000000Z",
            "a leap day"
        );
        assert_eq!(utc_stamp(1_700_000_000_000), "20231114T221320Z");
        assert_eq!(utc_stamp(4_102_444_799_000), "20991231T235959Z");
        assert_eq!(utc_stamp(-5), "19700101T000000Z");
    }
}
