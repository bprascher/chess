//! DD-ST-021 (part C): the SQL of a restore, as repository functions over the **staged copy**
//! (SDD 3.6: "the same code runs on the store thread, on a restore copy and in tests"). No file,
//! no thread and no timer here; `restore.rs` owns those. Also used by the import (DD-ST-022) for
//! the slot rows of an imported unfinished game.

use chess_domain::{GameId, PlayerId};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use uuid::Uuid;

use crate::error::StoreError;
use crate::repo::{parse_text, parse_uuid, uuid_text};

/// What the copy stores of a game that a journal names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct StoredGame {
    pub status: String,
    pub journal_seq: i64,
}

impl StoredGame {
    /// A terminal row: the finalize, abort or void of the game has committed (or the game was
    /// imported as a finished record).
    pub(crate) fn is_final(&self) -> bool {
        self.status != "in_progress"
    }
}

pub(crate) fn stored_game(conn: &Connection, game: Uuid) -> Result<Option<StoredGame>, StoreError> {
    Ok(conn
        .query_row(
            "SELECT status, journal_seq FROM game WHERE uuid = ?1",
            [uuid_text(game)],
            |row| {
                Ok(StoredGame {
                    status: row.get(0)?,
                    journal_seq: row.get(1)?,
                })
            },
        )
        .optional()?)
}

/// Whether every Player of `ids` exists in the copy (matched by uuid, FIND-ST-01).
pub(crate) fn players_exist(conn: &Connection, ids: &[Uuid]) -> Result<bool, StoreError> {
    for id in ids {
        let found = conn
            .query_row(
                "SELECT 1 FROM player WHERE uuid = ?1",
                [uuid_text(*id)],
                |_| Ok(()),
            )
            .optional()?;
        if found.is_none() {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Number of `MOVE` rows of the game (0 for an unknown game).
pub(crate) fn move_count(conn: &Connection, game: Uuid) -> Result<u64, StoreError> {
    let count: i64 = conn.query_row(
        "SELECT count(*) FROM move WHERE game_id = (SELECT id FROM game WHERE uuid = ?1)",
        [uuid_text(game)],
        |row| row.get(0),
    )?;
    Ok(u64::try_from(count).unwrap_or(0))
}

/// The copy carries the process and lease rows of the moment the backup was taken. They describe
/// processes of that moment, not of the restored store, and `PROCESS_HEARTBEAT` decides who is
/// live: a row of a pid that is alive again would read as a live peer. Both tables are display
/// and liveness only (SDD 3.11.6), so the restore empties them (ASM-C-3).
pub(crate) fn clear_liveness_rows(conn: &Connection) -> Result<(), StoreError> {
    conn.execute("DELETE FROM game_lease", [])?;
    conn.execute("DELETE FROM process_heartbeat", [])?;
    Ok(())
}

/// What `place_slots` found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum SlotOutcome {
    /// Every holder of the game now holds its slot (or already did).
    Placed,
    /// Another game holds the slot of one of the holders; nothing was written for this game.
    Taken {
        holder: GameId,
        player: PlayerId,
        mode: chess_domain::Mode,
    },
}

/// Inserts the `UNFINISHED_SLOT` rows of an `in_progress` game with the holder rule of
/// `start_game` (architecture 7.4): h-h each human, h-c the human only, c-c each computer, one
/// row for self-play. All or none: a slot held by **another** game writes nothing. A game that
/// is not `in_progress` or unknown places nothing. Own transaction; `place_slots_in` is the
/// part for a caller that holds one.
pub(crate) fn place_slots(conn: &mut Connection, game: GameId) -> Result<SlotOutcome, StoreError> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let outcome = place_slots_in(&tx, game)?;
    if outcome == SlotOutcome::Placed {
        tx.commit()?;
    }
    Ok(outcome)
}

/// `place_slots` inside the caller's transaction (it writes nothing when it answers `Taken`).
pub(crate) fn place_slots_in(tx: &Connection, game: GameId) -> Result<SlotOutcome, StoreError> {
    let row = tx
        .query_row(
            "SELECT g.id, g.white_id, g.black_id, g.matchup, g.mode, g.status, \
             w.kind, b.kind FROM game g \
             LEFT JOIN player w ON w.id = g.white_id LEFT JOIN player b ON b.id = g.black_id \
             WHERE g.uuid = ?1",
            [uuid_text(game.as_uuid())],
            |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, Option<i64>>(1)?,
                    r.get::<_, Option<i64>>(2)?,
                    r.get::<_, Option<String>>(3)?,
                    r.get::<_, Option<String>>(4)?,
                    r.get::<_, String>(5)?,
                    r.get::<_, Option<String>>(6)?,
                    r.get::<_, Option<String>>(7)?,
                ))
            },
        )
        .optional()?;
    let Some((key, Some(white), Some(black), Some(matchup), Some(mode), status, wk, bk)) = row
    else {
        return Ok(SlotOutcome::Placed);
    };
    if status != "in_progress" {
        return Ok(SlotOutcome::Placed);
    }
    let (white_human, black_human) = (
        wk.as_deref() == Some("human"),
        bk.as_deref() == Some("human"),
    );
    let mut holders: Vec<i64> = Vec::new();
    for (player, human) in [(white, white_human), (black, black_human)] {
        let holds = match matchup.as_str() {
            "cc" => true,
            _ => human,
        };
        if holds && !holders.contains(&player) {
            holders.push(player);
        }
    }
    for player in &holders {
        let holder: Option<(String, String)> = tx
            .query_row(
                "SELECT g.uuid, p.uuid FROM unfinished_slot s JOIN game g ON g.id = s.game_id \
                 JOIN player p ON p.id = s.player_id \
                 WHERE s.player_id = ?1 AND s.mode = ?2 AND s.game_id <> ?3",
                params![player, mode, key],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        if let Some((holder, owner)) = holder {
            return Ok(SlotOutcome::Taken {
                holder: GameId::from_uuid(parse_uuid(&holder)?),
                player: PlayerId::from_uuid(parse_uuid(&owner)?),
                mode: parse_text(&mode)?,
            });
        }
    }
    for player in &holders {
        tx.execute(
            "INSERT OR IGNORE INTO unfinished_slot (player_id, mode, game_id) VALUES (?1, ?2, ?3)",
            params![player, mode, key],
        )?;
    }
    Ok(SlotOutcome::Placed)
}

/// Removes a game that this restore **created** from its journal and its `MOVE` rows: it could
/// not get its slot, so it goes to `unrestored/` and must not stay as a row with no slot. Only
/// an `in_progress` row is removed (a created game that was finalized is final and keeps its
/// row); the caller passes only games it created.
pub(crate) fn delete_created_game(conn: &mut Connection, game: GameId) -> Result<(), StoreError> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let key: Option<i64> = tx
        .query_row(
            "SELECT id FROM game WHERE uuid = ?1 AND status = 'in_progress'",
            [uuid_text(game.as_uuid())],
            |r| r.get(0),
        )
        .optional()?;
    if let Some(key) = key {
        tx.execute("DELETE FROM move_eval WHERE game_id = ?1", [key])?;
        tx.execute("DELETE FROM move WHERE game_id = ?1", [key])?;
        tx.execute("DELETE FROM game_lease WHERE game_id = ?1", [key])?;
        tx.execute("DELETE FROM analysis_job WHERE game_id = ?1", [key])?;
        tx.execute("DELETE FROM game WHERE id = ?1", [key])?;
    }
    tx.commit()?;
    Ok(())
}

/// The Players named by the games, white then black, without duplicates.
pub(crate) fn players_of_games(
    conn: &Connection,
    games: &[GameId],
) -> Result<Vec<PlayerId>, StoreError> {
    let mut out: Vec<PlayerId> = Vec::new();
    for game in games {
        let mut statement = conn.prepare(
            "SELECT p.uuid FROM game g JOIN player p ON p.id IN (g.white_id, g.black_id) \
             WHERE g.uuid = ?1 ORDER BY p.id",
        )?;
        let rows = statement.query_map([uuid_text(game.as_uuid())], |r| r.get::<_, String>(0))?;
        for row in rows {
            let id = PlayerId::from_uuid(parse_uuid(&row?)?);
            if !out.contains(&id) {
                out.push(id);
            }
        }
    }
    Ok(out)
}

/// `PRAGMA foreign_key_check` is empty: no row of the copy points at a row that is absent.
pub(crate) fn foreign_keys_hold(conn: &Connection) -> Result<bool, StoreError> {
    let mut statement = conn.prepare("PRAGMA foreign_key_check")?;
    let mut rows = statement.query([])?;
    Ok(rows.next()?.is_none())
}

/// Folds the WAL into the main file and truncates it, so the copy is one self-contained file
/// that a rename can install (a stale `-wal` beside the new `chess.db` would be applied to it).
pub(crate) fn checkpoint_truncate(conn: &Connection) -> Result<(), StoreError> {
    let (busy, _, _): (i64, i64, i64) =
        conn.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?))
        })?;
    if busy != 0 {
        return Err(StoreError::Busy);
    }
    Ok(())
}

/// `PRAGMA quick_check` is `ok`.
pub(crate) fn quick_check_ok(conn: &Connection) -> Result<bool, StoreError> {
    let result: String = conn.pragma_query_value(None, "quick_check", |row| row.get(0))?;
    Ok(result == "ok")
}
