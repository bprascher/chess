//! DD-ST-022 SQL (SDD 3.11.9): the reads of an export snapshot, the five lookups of the import
//! preview, and the import transaction. Repository functions over `&Connection`; no file, no
//! thread. Rows refer to each other by uuid; the integer row keys are looked up inside the
//! transaction and never leave this module (D-40).

use std::path::Path;

use chess_domain::{GameId, PlayerId, PlayerKind, RosterSeed, Track, WallMs};
use rusqlite::types::Value;
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};

use crate::api::{GameRecord, MoveRow, PlayerRecord};
use crate::api_analysis::{MoveEvalRow, VariationRecord};
use crate::error::{Entity, StoreError};
use crate::repo::game::{GAME_SELECT, collect};
use crate::repo::lifecycle::fault_check;
use crate::repo::restore::{SlotOutcome, place_slots_in};
use crate::repo::{
    analysis, game, game_key, invariant, parse_text, parse_uuid, player, player_key, to_i64,
    uuid_text,
};
use crate::rowio::{
    AppSettingRow, GameImport, GameTagRow, ImportOutcome, ImportPlan, Merge, PlayerImport,
    PreferencesRow, RatingRow,
};

// ------------------------------------------------------------------------------- the snapshot

/// Pins the read snapshot: `BEGIN` and one read, so that the WAL snapshot is taken now and not at
/// the first table the caller happens to read.
pub(crate) fn begin_snapshot(conn: &Connection) -> Result<(), StoreError> {
    conn.execute_batch("BEGIN")?;
    let _: i64 = conn.query_row("SELECT count(*) FROM sqlite_master", [], |r| r.get(0))?;
    Ok(())
}

pub(crate) fn players(conn: &Connection) -> Result<Vec<PlayerRecord>, StoreError> {
    player::list_players(conn, None, true)
}

pub(crate) fn preferences(conn: &Connection) -> Result<Vec<PreferencesRow>, StoreError> {
    let mut statement = conn.prepare(
        "SELECT p.uuid, x.json FROM preferences x JOIN player p ON p.id = x.player_id \
         ORDER BY x.player_id",
    )?;
    let rows = statement.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
    let mut out = Vec::new();
    for row in rows {
        let (uuid, json) = row?;
        out.push(PreferencesRow {
            player: PlayerId::from_uuid(parse_uuid(&uuid)?),
            json,
        });
    }
    Ok(out)
}

pub(crate) fn ratings(conn: &Connection) -> Result<Vec<RatingRow>, StoreError> {
    let mut statement = conn.prepare(
        "SELECT p.uuid, h.track, g.uuid, h.rating_before, h.rating_after, h.k, h.at \
         FROM rating_history h JOIN player p ON p.id = h.player_id \
         LEFT JOIN game g ON g.id = h.game_id ORDER BY h.id",
    )?;
    let rows = statement.query_map([], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, Option<String>>(2)?,
            r.get::<_, i64>(3)?,
            r.get::<_, i64>(4)?,
            r.get::<_, i64>(5)?,
            r.get::<_, i64>(6)?,
        ))
    })?;
    let mut out = Vec::new();
    for row in rows {
        let (player, track, game, before, after, k, at) = row?;
        out.push(RatingRow {
            player: PlayerId::from_uuid(parse_uuid(&player)?),
            track: parse_text::<Track>(&track)?,
            game: game
                .map(|g| parse_uuid(&g).map(GameId::from_uuid))
                .transpose()?,
            rating_before: crate::repo::from_i64_i32(before)?,
            rating_after: crate::repo::from_i64_i32(after)?,
            k: crate::repo::from_i64_i32(k)?,
            at: WallMs(at),
        });
    }
    Ok(out)
}

/// Every game in primary-key order (`list_games` orders by start time, which is not the key).
pub(crate) fn games(conn: &Connection) -> Result<Vec<GameRecord>, StoreError> {
    collect(conn, &format!("{GAME_SELECT} ORDER BY g.id"), &[])
}

pub(crate) fn moves(conn: &Connection, id: GameId) -> Result<Vec<MoveRow>, StoreError> {
    game::game_moves(conn, id)
}

pub(crate) fn evals(conn: &Connection, id: GameId) -> Result<Vec<MoveEvalRow>, StoreError> {
    // Not `get_game_analysis`: it opens a transaction of its own, which a snapshot already holds.
    let key = game_key(conn, id)?;
    let mut statement = conn.prepare(
        "SELECT ply, cp, mate, best_uci, cp_loss, flag, depth, engine_version \
         FROM move_eval WHERE game_id = ?1 ORDER BY ply",
    )?;
    let rows = statement.query_map([key], |row| {
        Ok((
            row.get::<_, i64>(0)?,
            row.get::<_, Option<i64>>(1)?,
            row.get::<_, Option<i64>>(2)?,
            row.get::<_, Option<String>>(3)?,
            row.get::<_, Option<i64>>(4)?,
            row.get::<_, Option<String>>(5)?,
            row.get::<_, Option<i64>>(6)?,
            row.get::<_, String>(7)?,
        ))
    })?;
    let mut out = Vec::new();
    for item in rows {
        let (ply, cp, mate, best_uci, cp_loss, flag, depth, engine_version) = item?;
        out.push(MoveEvalRow {
            game: id,
            ply: crate::repo::from_i64_u32(ply)?,
            cp: crate::repo::opt_i32(cp)?,
            mate: crate::repo::opt_i32(mate)?,
            best_uci,
            cp_loss: crate::repo::opt_i32(cp_loss)?,
            flag: flag
                .as_deref()
                .map(parse_text::<crate::api_analysis::EvalFlag>)
                .transpose()?,
            depth: depth.map(crate::repo::from_i64_u32).transpose()?,
            engine_version,
        });
    }
    Ok(out)
}

pub(crate) fn tags(conn: &Connection, id: GameId) -> Result<Vec<GameTagRow>, StoreError> {
    let key = game_key(conn, id)?;
    let mut statement =
        conn.prepare("SELECT name, value FROM game_tag WHERE game_id = ?1 ORDER BY name")?;
    let rows = statement.query_map([key], |r| {
        Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
    })?;
    let mut out = Vec::new();
    for row in rows {
        let (name, value) = row?;
        out.push(GameTagRow {
            game: id,
            name,
            value,
        });
    }
    Ok(out)
}

pub(crate) fn variations(
    conn: &Connection,
    id: GameId,
) -> Result<Vec<VariationRecord>, StoreError> {
    analysis::list_variations(conn, id)
}

pub(crate) fn settings(conn: &Connection) -> Result<Vec<AppSettingRow>, StoreError> {
    let mut statement =
        conn.prepare("SELECT setting_key, value FROM app_setting ORDER BY setting_key")?;
    let rows = statement.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
    let mut out = Vec::new();
    for row in rows {
        let (key, value) = row?;
        out.push(AppSettingRow { key, value });
    }
    Ok(out)
}

// -------------------------------------------------------------------------------- the lookups

pub(crate) fn find_players_by_uuid(
    conn: &Connection,
    ids: &[PlayerId],
) -> Result<Vec<PlayerRecord>, StoreError> {
    let mut out = Vec::new();
    for id in ids {
        let sql = format!("{} WHERE p.uuid = ?1", player::PLAYER_SELECT);
        let found = conn
            .query_row(&sql, [uuid_text(id.as_uuid())], |row| {
                Ok(player::record_from_row(row))
            })
            .optional()?
            .transpose()?;
        out.extend(found);
    }
    out.sort_by_key(|p| p.id);
    out.dedup_by_key(|p| p.id);
    Ok(out)
}

pub(crate) fn find_computer_by_roster(
    conn: &Connection,
    keys: &[(RosterSeed, u32)],
) -> Result<Vec<PlayerRecord>, StoreError> {
    let mut out = Vec::new();
    for (seed, index) in keys {
        let sql = format!(
            "{} WHERE c.roster_seed = ?1 AND c.roster_index = ?2",
            player::PLAYER_SELECT
        );
        let found = conn
            .query_row(&sql, params![seed.get(), index], |row| {
                Ok(player::record_from_row(row))
            })
            .optional()?
            .transpose()?;
        out.extend(found);
    }
    out.sort_by_key(|p| p.id);
    out.dedup_by_key(|p| p.id);
    Ok(out)
}

pub(crate) fn find_games_by_uuid(
    conn: &Connection,
    ids: &[GameId],
) -> Result<Vec<GameRecord>, StoreError> {
    let mut out = Vec::new();
    for id in ids {
        out.extend(game::find_game(conn, *id)?);
    }
    out.sort_by_key(|g| g.id);
    out.dedup_by_key(|g| g.id);
    Ok(out)
}

/// Players whose name equals one of `names` exactly (`name` is `COLLATE BINARY`, PLY-6).
pub(crate) fn find_name_conflicts(
    conn: &Connection,
    names: &[String],
) -> Result<Vec<PlayerRecord>, StoreError> {
    let mut out = Vec::new();
    for name in names {
        out.extend(player::find_player_by_name(conn, name)?);
    }
    out.sort_by_key(|p| p.id);
    out.dedup_by_key(|p| p.id);
    Ok(out)
}

pub(crate) fn find_games_by_content_hash(
    conn: &Connection,
    hashes: &[String],
) -> Result<Vec<GameRecord>, StoreError> {
    let mut out = Vec::new();
    for hash in hashes {
        let sql = format!("{GAME_SELECT} WHERE g.content_hash = ?1 ORDER BY g.id");
        out.extend(collect(conn, &sql, &[hash])?);
    }
    out.sort_by_key(|g| g.id);
    out.dedup_by_key(|g| g.id);
    Ok(out)
}

// ---------------------------------------------------------------------------------- the import

fn not_found_player(id: PlayerId) -> StoreError {
    StoreError::NotFound {
        entity: Entity::Player,
        id: id.as_uuid(),
    }
}

fn exists(conn: &Connection, table: &str, uuid: uuid::Uuid) -> Result<Option<i64>, StoreError> {
    let sql = match table {
        "player" => "SELECT id FROM player WHERE uuid = ?1",
        _ => "SELECT id FROM game WHERE uuid = ?1",
    };
    Ok(conn
        .query_row(sql, [uuid_text(uuid)], |r| r.get(0))
        .optional()?)
}

fn name_taken(conn: &Connection, name: &str, except: Option<i64>) -> Result<bool, StoreError> {
    Ok(conn
        .query_row(
            "SELECT 1 FROM player WHERE name = ?1 AND (?2 IS NULL OR id <> ?2)",
            params![name, except],
            |_| Ok(()),
        )
        .optional()?
        .is_some())
}

/// Writes the `PLAYER` row (and profile and preferences) of one import entry; returns its key.
fn write_player(tx: &Connection, entry: &PlayerImport) -> Result<i64, StoreError> {
    let record = &entry.player;
    if entry.ratings.iter().any(|r| r.player != record.id)
        || record.computer.is_some() != (record.kind == PlayerKind::Computer)
    {
        return Err(StoreError::InvariantViolated);
    }
    let existing = exists(tx, "player", record.id.as_uuid())?;
    let key = match (entry.merge, existing) {
        (Merge::Insert, Some(_)) => return Err(StoreError::InvariantViolated),
        (Merge::Replace, None) => return Err(not_found_player(record.id)),
        (Merge::Insert, None) => {
            if name_taken(tx, &record.name, None)? {
                return Err(StoreError::NameTaken);
            }
            tx.execute(
                "INSERT INTO player (uuid, kind, name, start_category, strict_elo, training_elo, \
                 strict_rated_games, training_rated_games, reset_at, archived, created_at) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                params![
                    uuid_text(record.id.as_uuid()),
                    record.kind.as_str(),
                    record.name,
                    record.start_category.as_str(),
                    record.strict_elo,
                    record.training_elo,
                    record.strict_rated_games,
                    record.training_rated_games,
                    record.reset_at.map(|w| w.0),
                    i64::from(record.archived),
                    record.created_at.0,
                ],
            )?;
            tx.last_insert_rowid()
        }
        (Merge::Replace, Some(key)) => {
            let kind: String =
                tx.query_row("SELECT kind FROM player WHERE id = ?1", [key], |r| r.get(0))?;
            if kind != record.kind.as_str() {
                return Err(StoreError::InvariantViolated);
            }
            if name_taken(tx, &record.name, Some(key))? {
                return Err(StoreError::NameTaken);
            }
            tx.execute(
                "UPDATE player SET name = ?2, start_category = ?3, strict_elo = ?4, \
                 training_elo = ?5, strict_rated_games = ?6, training_rated_games = ?7, \
                 reset_at = ?8, archived = ?9, created_at = ?10 WHERE id = ?1",
                params![
                    key,
                    record.name,
                    record.start_category.as_str(),
                    record.strict_elo,
                    record.training_elo,
                    record.strict_rated_games,
                    record.training_rated_games,
                    record.reset_at.map(|w| w.0),
                    i64::from(record.archived),
                    record.created_at.0,
                ],
            )?;
            tx.execute("DELETE FROM computer_profile WHERE player_id = ?1", [key])?;
            key
        }
    };
    if let Some(profile) = &record.computer {
        let taken: Option<i64> = tx
            .query_row(
                "SELECT player_id FROM computer_profile \
                 WHERE roster_seed = ?1 AND roster_index = ?2 AND player_id <> ?3",
                params![profile.roster_seed.get(), profile.roster_index, key],
                |r| r.get(0),
            )
            .optional()?;
        if taken.is_some() {
            return Err(StoreError::RosterIndexTaken);
        }
        let p = &profile.personality;
        tx.execute(
            "INSERT INTO computer_profile (player_id, roster_seed, roster_index, skill_level, \
             depth_limit, movetime_ms, uci_elo, error_permille, error_multipv) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                key,
                profile.roster_seed.get(),
                profile.roster_index,
                p.skill_level,
                p.depth_limit,
                p.movetime_ms,
                p.uci_elo,
                p.error_permille,
                p.error_multipv
            ],
        )?;
    }
    if let Some(json) = &entry.preferences_json {
        tx.execute(
            "INSERT OR REPLACE INTO preferences (player_id, json) VALUES (?1, ?2)",
            params![key, json],
        )?;
    }
    Ok(key)
}

fn opt_player_key(tx: &Connection, id: Option<PlayerId>) -> Result<Option<i64>, StoreError> {
    id.map(|p| player_key(tx, p)).transpose()
}

fn int(value: i64) -> Value {
    Value::Integer(value)
}

fn opt_int(value: Option<i64>) -> Value {
    value.map_or(Value::Null, Value::Integer)
}

fn opt_text(value: Option<&str>) -> Value {
    value.map_or(Value::Null, |t| Value::Text(t.to_owned()))
}

fn opt_u(value: Option<u64>) -> Result<Value, StoreError> {
    Ok(opt_int(value.map(to_i64).transpose()?))
}

/// The 29 column values of a `GAME` row after its uuid, in the order of `GAME_COLUMNS`.
fn game_values(
    g: &GameRecord,
    white: Option<i64>,
    black: Option<i64>,
    voided_by: Option<i64>,
) -> Result<Vec<Value>, StoreError> {
    Ok(vec![
        opt_int(white),
        opt_int(black),
        opt_text(g.matchup.map(|m| m.as_str())),
        opt_text(g.mode.map(|m| m.as_str())),
        int(i64::from(g.rated)),
        int(i64::from(g.self_play)),
        int(i64::from(g.custom_start)),
        opt_text(g.start_fen.as_deref()),
        opt_text(g.clock.map(|c| c.to_spec_text()).as_deref()),
        opt_u(g.white_clock_ms)?,
        opt_u(g.black_clock_ms)?,
        Value::Text(g.status.as_str().to_owned()),
        opt_text(g.result.map(|r| r.as_str())),
        opt_text(g.termination.as_deref()),
        opt_int(voided_by),
        opt_text(g.eco.as_deref()),
        opt_text(g.opening_name.as_deref()),
        opt_int(g.started_at.map(|w| w.0)),
        opt_int(g.ended_at.map(|w| w.0)),
        opt_u(g.white_time_used_ms)?,
        opt_u(g.black_time_used_ms)?,
        opt_u(g.total_active_ms)?,
        int(i64::from(g.analysis_used)),
        opt_int(g.white_elo_before.map(i64::from)),
        opt_int(g.white_elo_after.map(i64::from)),
        opt_int(g.black_elo_before.map(i64::from)),
        opt_int(g.black_elo_after.map(i64::from)),
        opt_text(g.content_hash.as_deref()),
        int(to_i64(g.journal_seq)?),
    ])
}

const GAME_COLUMNS: [&str; 29] = [
    "white_id",
    "black_id",
    "matchup",
    "mode",
    "rated",
    "self_play",
    "custom_start",
    "start_fen",
    "clock_spec",
    "white_clock_ms",
    "black_clock_ms",
    "status",
    "result",
    "termination",
    "voided_by",
    "eco",
    "opening_name",
    "started_at",
    "ended_at",
    "white_time_used_ms",
    "black_time_used_ms",
    "total_active_ms",
    "analysis_used",
    "white_elo_before",
    "white_elo_after",
    "black_elo_before",
    "black_elo_after",
    "content_hash",
    "journal_seq",
];

/// Writes the `GAME` row and the rows that belong to it (moves, evaluations, tags, variations,
/// slots). A replacement updates the row in place (it keeps its key and so the rating rows
/// that name it) and deletes the rows it owns before the imported ones are written.
fn write_game(tx: &Connection, entry: &GameImport) -> Result<(), StoreError> {
    let g = &entry.game;
    let values = game_values(
        g,
        opt_player_key(tx, g.white)?,
        opt_player_key(tx, g.black)?,
        opt_player_key(tx, g.voided_by)?,
    )?;
    let existing = exists(tx, "game", g.id.as_uuid())?;
    let key = match (entry.merge, existing) {
        (Merge::Insert, Some(_)) => return Err(StoreError::InvariantViolated),
        (Merge::Replace, None) => {
            return Err(StoreError::NotFound {
                entity: Entity::Game,
                id: g.id.as_uuid(),
            });
        }
        (Merge::Insert, None) => {
            let columns = format!("uuid, {}", GAME_COLUMNS.join(", "));
            let marks: Vec<String> = (1..=GAME_COLUMNS.len() + 1)
                .map(|n| format!("?{n}"))
                .collect();
            let mut all = vec![Value::Text(uuid_text(g.id.as_uuid()))];
            all.extend(values);
            tx.execute(
                &format!("INSERT INTO game ({columns}) VALUES ({})", marks.join(", ")),
                rusqlite::params_from_iter(all),
            )?;
            tx.last_insert_rowid()
        }
        (Merge::Replace, Some(key)) => {
            for table in [
                "move_eval",
                "move",
                "game_tag",
                "variation",
                "analysis_job",
                "game_lease",
                "unfinished_slot",
            ] {
                tx.execute(&format!("DELETE FROM {table} WHERE game_id = ?1"), [key])?;
            }
            let sets: Vec<String> = GAME_COLUMNS
                .iter()
                .enumerate()
                .map(|(i, c)| format!("{c} = ?{}", i + 2))
                .collect();
            let mut all = vec![Value::Integer(key)];
            all.extend(values);
            tx.execute(
                &format!("UPDATE game SET {} WHERE id = ?1", sets.join(", ")),
                rusqlite::params_from_iter(all),
            )?;
            key
        }
    };
    for m in &entry.moves {
        let (white, black) = m
            .clocks_ms
            .map_or((None, None), |(w, b)| (Some(w), Some(b)));
        tx.execute(
            "INSERT INTO move (game_id, ply, san, uci, fen_after, think_ms, white_clock_ms,              black_clock_ms, played_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                key,
                m.ply,
                m.san,
                m.uci,
                m.fen_after,
                m.think_ms.map(to_i64).transpose()?,
                white.map(to_i64).transpose()?,
                black.map(to_i64).transpose()?,
                m.played_at.map(|w| w.0),
            ],
        )?;
    }
    for e in &entry.evals {
        if e.game != g.id {
            return Err(StoreError::InvariantViolated);
        }
        tx.execute(
            "INSERT INTO move_eval (game_id, ply, cp, mate, best_uci, cp_loss, flag, depth,              engine_version) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                key,
                e.ply,
                e.cp,
                e.mate,
                e.best_uci,
                e.cp_loss,
                e.flag.map(|f| f.as_str()),
                e.depth,
                e.engine_version
            ],
        )?;
    }
    for t in &entry.tags {
        if t.game != g.id {
            return Err(StoreError::InvariantViolated);
        }
        tx.execute(
            "INSERT INTO game_tag (game_id, name, value) VALUES (?1, ?2, ?3)",
            params![key, t.name, t.value],
        )?;
    }
    for v in &entry.variations {
        if v.game != g.id {
            return Err(StoreError::InvariantViolated);
        }
        tx.execute(
            "INSERT INTO variation (game_id, from_ply, pgn, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![key, v.from_ply, v.pgn, v.created_at.0],
        )?;
    }
    if let SlotOutcome::Taken {
        holder,
        player,
        mode,
    } = place_slots_in(tx, g.id)?
    {
        return Err(StoreError::SlotTaken {
            game_id: holder,
            mode,
            player_id: player,
        });
    }
    Ok(())
}

/// Replaces the rating history of a Player with the imported rows (after every game exists).
fn write_ratings(tx: &Connection, entry: &PlayerImport) -> Result<(), StoreError> {
    let key = player_key(tx, entry.player.id)?;
    if entry.merge == Merge::Replace {
        tx.execute("DELETE FROM rating_history WHERE player_id = ?1", [key])?;
    }
    for r in &entry.ratings {
        let game = r.game.map(|g| game_key(tx, g)).transpose()?;
        tx.execute(
            "INSERT INTO rating_history (player_id, track, game_id, rating_before, rating_after, \
             k, at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                key,
                r.track.as_str(),
                game,
                r.rating_before,
                r.rating_after,
                r.k,
                r.at.0
            ],
        )?;
    }
    Ok(())
}

/// `apply_import(plan)` (SDD 3.11.9): one `BEGIN EXCLUSIVE` transaction. Players first, then
/// games, then rating history, then the post-check of ELO-1 for every affected Player; any error
/// drops the transaction and nothing is written. `skip` are the games to be replaced that are
/// open elsewhere: their entries are not applied.
pub(crate) fn apply_import(
    conn: &mut Connection,
    plan: &ImportPlan,
    skip: &[GameId],
    ctx: &Path,
) -> Result<ImportOutcome, StoreError> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Exclusive)?;
    let mut outcome = ImportOutcome {
        players_inserted: 0,
        players_replaced: 0,
        games_inserted: 0,
        games_replaced: 0,
        games_skipped_open: Vec::new(),
        pre_import_copy: std::path::PathBuf::new(),
    };
    let mut affected: Vec<PlayerId> = Vec::new();
    for entry in &plan.players {
        write_player(&tx, entry)?;
        match entry.merge {
            Merge::Insert => outcome.players_inserted += 1,
            Merge::Replace => outcome.players_replaced += 1,
        }
        affected.push(entry.player.id);
    }
    for entry in &plan.games {
        if skip.contains(&entry.game.id) {
            outcome.games_skipped_open.push(entry.game.id);
            continue;
        }
        write_game(&tx, entry)?;
        match entry.merge {
            Merge::Insert => outcome.games_inserted += 1,
            Merge::Replace => outcome.games_replaced += 1,
        }
        affected.extend(entry.game.white.into_iter().chain(entry.game.black));
    }
    for entry in &plan.players {
        write_ratings(&tx, entry)?;
    }
    affected.sort();
    affected.dedup();
    if let Some(check) = invariant::check_rating_invariant_in(&tx, &affected)?
        .into_iter()
        .next()
    {
        return Err(StoreError::ImportInvariant { check });
    }
    fault_check("import.before_commit", ctx)?;
    tx.commit()?;
    Ok(outcome)
}
