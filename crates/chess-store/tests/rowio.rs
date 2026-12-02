//! DD-ST-022 `RowIo` (SDD 3.11.9, IFP-ST-05): CT-ST-060..064 (typed export snapshot, import
//! transaction with replacements and kept-both rows, the five lookups, the pre-import copy, the
//! `ImportInvariant` post-check) and the UUID-only boundary of the new files (UT-ST-038).
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "integration-test crate: clippy.toml allows these only inside #[test] functions, and the helpers here exist to abort a failing fixture"
)]

mod common;

use std::path::Path;
use std::time::Duration;

use chess_domain::{Category, Matchup, Mode, RosterSeed, Track, WallMs};
use chess_store::journal::format::JournalRecord;
use chess_store::{
    AppSettingRow, ExclusiveReason, GameImport, GameTagRow, ImportPlan, Merge, MoveEvalRow,
    MoveRow, PlayerImport, PlayerRecord, PreferencesRow, RatingRow, Store, StoreError,
    VariationRecord,
};
use common::world::{self, append};
use common::{block_on, computer, gid, human, new_game, open_in, pid, raw};
use rusqlite::Connection;
use tempfile::TempDir;

const BARRIER: Duration = Duration::from_secs(2);

/// Ann (1), Bob (2), computer 10; game 50 (Ann-Bob) completed with two moves, an evaluation, a
/// tag and a variation; game 51 (Ann-Bot... Ann is free again) in progress with one move; one
/// app setting. Returns the store (still open) and its directory.
fn rich() -> (TempDir, Store) {
    let dir = TempDir::new().unwrap();
    let store = open_in(dir.path()).store;
    block_on(store.register_player(human(1, "Ann"))).unwrap();
    block_on(store.register_player(human(2, "Bob"))).unwrap();
    block_on(store.insert_computers(vec![computer(10, "Bot", 7, 3, 4)])).unwrap();
    block_on(store.start_game(new_game(
        50,
        pid(1),
        pid(2),
        Matchup::HumanHuman,
        Mode::Strict,
    )))
    .unwrap();
    let writer = store.journal().unwrap().create(&gid(50)).unwrap();
    let records: Vec<JournalRecord> = vec![
        append(&writer, 10_000, world::start(50, 1, 2)),
        append(&writer, 10_001, common::jb::mv(0)),
        append(&writer, 10_002, common::jb::mv(1)),
        append(&writer, 10_003, world::end(9_000_000)),
    ];
    block_on(store.apply_records(gid(50), records)).unwrap();
    writer.close_final().unwrap();
    block_on(store.start_game(new_game(
        51,
        pid(1),
        pid(10),
        Matchup::HumanComputer,
        Mode::Strict,
    )))
    .unwrap();
    let writer = store.journal().unwrap().create(&gid(51)).unwrap();
    let records = vec![
        append(&writer, 11_000, world::start_hc(51, 1, 10)),
        append(&writer, 11_001, common::jb::mv(0)),
    ];
    block_on(store.apply_records(gid(51), records)).unwrap();
    drop(writer);
    block_on(store.upsert_move_eval(MoveEvalRow {
        game: gid(50),
        ply: 1,
        cp: Some(31),
        mate: None,
        best_uci: Some("e2e4".into()),
        cp_loss: Some(0),
        flag: None,
        depth: Some(12),
        engine_version: "sf".into(),
    }))
    .unwrap();
    block_on(store.save_variation(gid(50), 1, "1... c5".into())).unwrap();
    block_on(store.set_app_setting("theme".into(), "dark".into())).unwrap();
    raw(dir.path())
        .execute(
            "INSERT INTO game_tag (game_id, name, value) \
             VALUES ((SELECT id FROM game WHERE uuid = ?1), 'Event', 'Club')",
            [uuid::Uuid::from_u128(50).hyphenated().to_string()],
        )
        .unwrap();
    (dir, store)
}

/// The rows that an import can change, as text, for "nothing changed" comparisons.
fn dump(dir: &Path) -> Vec<Vec<Vec<String>>> {
    let c = raw(dir);
    let mut out = Vec::new();
    for sql in [
        "SELECT * FROM player ORDER BY id",
        "SELECT * FROM computer_profile ORDER BY player_id",
        "SELECT * FROM preferences ORDER BY player_id",
        "SELECT * FROM game ORDER BY id",
        "SELECT * FROM move ORDER BY game_id, ply",
        "SELECT * FROM move_eval ORDER BY game_id, ply",
        "SELECT * FROM rating_history ORDER BY id",
        "SELECT * FROM variation ORDER BY id",
        "SELECT * FROM game_tag ORDER BY game_id, name",
        "SELECT * FROM unfinished_slot ORDER BY player_id, mode",
        "SELECT * FROM analysis_job ORDER BY game_id",
    ] {
        let mut st = c.prepare(sql).unwrap();
        let n = st.column_count();
        let rows: Vec<Vec<String>> = st
            .query_map([], |r| {
                (0..n)
                    .map(|i| {
                        r.get::<_, rusqlite::types::Value>(i)
                            .map(|v| format!("{v:?}"))
                    })
                    .collect()
            })
            .unwrap()
            .map(Result::unwrap)
            .collect();
        out.push(rows);
    }
    out
}

fn count(dir: &Path, sql: &str) -> i64 {
    raw(dir).query_row(sql, [], |r| r.get(0)).unwrap()
}

fn pre_import_copies(dir: &Path) -> Vec<std::path::PathBuf> {
    let mut out: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| {
            p.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("chess.db.pre-import-")
        })
        .collect();
    out.sort();
    out
}

// ------------------------------------------------------------------------ export (CT-ST-060)

/// CT-ST-060: the snapshot holds every table as typed rows in primary-key order; unfinished
/// games and archived Players are in it; the rows equal what the store's own reads return.
#[test]
fn ct_st_060_the_export_snapshot_holds_every_table_as_typed_rows() {
    let (dir, store) = rich();
    block_on(store.archive_player(pid(2))).unwrap();
    let snapshot = block_on(store.export_snapshot(BARRIER)).unwrap();

    let players = snapshot.players().unwrap();
    assert_eq!(
        players.iter().map(|p| p.id).collect::<Vec<_>>(),
        [pid(1), pid(2), pid(10)]
    );
    assert!(players[1].archived, "archived Players are exported");
    assert_eq!(players, block_on(store.list_players(None, true)).unwrap());
    assert!(
        players[2].computer.is_some(),
        "the computer profile is in the row"
    );

    let games = snapshot.games().unwrap();
    assert_eq!(
        games.iter().map(|g| g.id).collect::<Vec<_>>(),
        [gid(50), gid(51)]
    );
    assert_eq!(games[1].status, chess_domain::GameStatus::InProgress);
    assert_eq!(
        games[1].white_clock_ms,
        block_on(store.get_game(gid(51))).unwrap().white_clock_ms
    );
    assert_eq!(
        snapshot.moves(gid(50)).unwrap(),
        block_on(store.game_moves(gid(50))).unwrap()
    );
    assert_eq!(snapshot.moves(gid(51)).unwrap().len(), 1);

    assert_eq!(
        snapshot.preferences().unwrap().len(),
        2,
        "two humans have preferences"
    );
    assert_eq!(
        snapshot.preferences().unwrap()[0],
        PreferencesRow {
            player: pid(1),
            json: "{\"v\":1}".into()
        }
    );
    let ratings = snapshot.ratings().unwrap();
    assert_eq!(
        ratings.len() as i64,
        count(dir.path(), "SELECT count(*) FROM rating_history")
    );
    assert!(
        ratings
            .iter()
            .any(|r| r.game == Some(gid(50)) && r.track == Track::Strict)
    );
    assert_eq!(snapshot.evals(gid(50)).unwrap().len(), 1);
    assert_eq!(
        snapshot.evals(gid(50)).unwrap()[0].best_uci.as_deref(),
        Some("e2e4")
    );
    assert_eq!(
        snapshot.tags(gid(50)).unwrap(),
        [GameTagRow {
            game: gid(50),
            name: "Event".into(),
            value: "Club".into()
        }]
    );
    assert_eq!(snapshot.variations(gid(50)).unwrap().len(), 1);
    assert_eq!(
        snapshot.settings().unwrap(),
        [AppSettingRow {
            key: "theme".into(),
            value: "dark".into()
        }]
    );
    for unknown in [
        snapshot.moves(gid(99)).map(drop),
        snapshot.evals(gid(99)).map(drop),
        snapshot.tags(gid(99)).map(drop),
        snapshot.variations(gid(99)).map(drop),
    ] {
        assert!(
            matches!(unknown, Err(StoreError::NotFound { .. })),
            "{unknown:?}"
        );
    }
}

/// CT-ST-060: the snapshot is one WAL snapshot: writes that commit after it began are not in it.
#[test]
fn ct_st_060_the_snapshot_does_not_see_later_commits() {
    let (_dir, store) = rich();
    let snapshot = block_on(store.export_snapshot(BARRIER)).unwrap();
    block_on(store.register_player(human(3, "Late"))).unwrap();
    assert_eq!(snapshot.players().unwrap().len(), 3);
    assert_eq!(block_on(store.list_players(None, true)).unwrap().len(), 4);
}

/// CT-ST-060 / 3.11.9: the export first waits for the apply backlog, so a record that the
/// database was too busy to take is in the snapshot; when the backlog stays, the export is
/// refused with `Busy`.
#[test]
fn ct_st_060_the_export_waits_for_the_backlog() {
    let (dir, store) = rich();
    let blocker = raw(dir.path());
    blocker.execute_batch("BEGIN IMMEDIATE").unwrap();
    let queued = block_on(store.apply_records(
        gid(51),
        vec![JournalRecord {
            seq: 3,
            wall_ms: 11_002,
            payload: common::jb::mv(1),
        }],
    ))
    .unwrap();
    assert_eq!(queued, chess_store::ApplyOutcome::Queued);
    let refused = block_on(store.export_snapshot(Duration::from_millis(300)));
    assert!(matches!(refused, Err(StoreError::Busy)), "{refused:?}");
    blocker.execute_batch("ROLLBACK").unwrap();
    let snapshot = block_on(store.export_snapshot(Duration::from_secs(10))).unwrap();
    assert_eq!(
        snapshot.moves(gid(51)).unwrap().len(),
        2,
        "the queued move is exported"
    );
}

// ------------------------------------------------------------------------ lookups

/// CT-ST-064 (preview): the five lookups answer from the store by uuid, roster key, name and
/// content hash, and return nothing for what is not there.
#[test]
fn the_five_lookups_find_what_the_preview_needs() {
    let (_dir, store) = rich();
    let found = block_on(store.find_players_by_uuid(vec![pid(10), pid(2), pid(99)])).unwrap();
    assert_eq!(
        found.iter().map(|p| p.id).collect::<Vec<_>>(),
        [pid(2), pid(10)]
    );
    assert!(
        block_on(store.find_players_by_uuid(vec![]))
            .unwrap()
            .is_empty()
    );

    let roster = block_on(store.find_computer_by_roster(vec![
        (RosterSeed::new(7), 3),
        (RosterSeed::new(7), 4),
        (RosterSeed::new(8), 3),
    ]))
    .unwrap();
    assert_eq!(roster.iter().map(|p| p.id).collect::<Vec<_>>(), [pid(10)]);

    let games = block_on(store.find_games_by_uuid(vec![gid(51), gid(50), gid(99)])).unwrap();
    assert_eq!(
        games.iter().map(|g| g.id).collect::<Vec<_>>(),
        [gid(50), gid(51)]
    );

    let names =
        block_on(store.find_name_conflicts(vec!["Bob".into(), "bob".into(), "Nobody".into()]))
            .unwrap();
    assert_eq!(
        names.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(),
        ["Bob"],
        "names are case-sensitive (PLY-6)"
    );

    let by_hash = block_on(
        store.find_games_by_content_hash(vec![world::HASH.into(), "sha256:v1:none".into()]),
    )
    .unwrap();
    assert_eq!(by_hash.iter().map(|g| g.id).collect::<Vec<_>>(), [gid(50)]);
}

// ------------------------------------------------------------------------ import (CT-ST-061..)

fn new_human(n: u128, name: &str) -> PlayerRecord {
    PlayerRecord {
        id: pid(n),
        kind: chess_domain::PlayerKind::Human,
        name: name.to_owned(),
        start_category: Category::Novice,
        strict_elo: 1210,
        training_elo: 1200,
        strict_rated_games: 1,
        training_rated_games: 0,
        reset_at: None,
        archived: false,
        created_at: WallMs(500),
        computer: None,
    }
}

fn points(player: u128, strict_after: i32) -> Vec<RatingRow> {
    let row = |track, before, after, game| RatingRow {
        player: pid(player),
        track,
        game,
        rating_before: before,
        rating_after: after,
        k: 0,
        at: WallMs(500),
    };
    vec![
        row(Track::Strict, 1200, 1200, None),
        row(Track::Training, 1200, 1200, None),
        row(Track::Strict, 1200, strict_after, Some(gid(80))),
    ]
}

fn imported_move(ply: u32) -> MoveRow {
    MoveRow {
        ply,
        san: format!("i{ply}"),
        uci: format!("iu{ply}"),
        fen_after: format!("ifen{ply}"),
        think_ms: Some(5),
        clocks_ms: None,
        played_at: Some(WallMs(600 + i64::from(ply))),
    }
}

/// Eve (new) and the imported game 80 (Eve against Ann, completed 1-0), with rows of every kind.
fn eve_plan() -> ImportPlan {
    let game = rich_game_record();
    ImportPlan {
        players: vec![PlayerImport {
            player: new_human(20, "Eve"),
            preferences_json: Some("{\"eve\":true}".into()),
            ratings: points(20, 1210),
            merge: Merge::Insert,
        }],
        games: vec![GameImport {
            game,
            moves: vec![imported_move(1), imported_move(2)],
            evals: vec![MoveEvalRow {
                game: gid(80),
                ply: 2,
                cp: None,
                mate: Some(3),
                best_uci: None,
                cp_loss: None,
                flag: None,
                depth: Some(9),
                engine_version: "sf".into(),
            }],
            tags: vec![GameTagRow {
                game: gid(80),
                name: "Site".into(),
                value: "Home".into(),
            }],
            variations: vec![VariationRecord {
                game: gid(80),
                from_ply: 1,
                pgn: "1... e5".into(),
                created_at: WallMs(700),
            }],
            merge: Merge::Insert,
        }],
    }
}

/// A completed game record (Eve white, Ann black) with every column the import must write.
fn rich_game_record() -> chess_store::GameRecord {
    use chess_domain::{GameResult, GameStatus};
    chess_store::GameRecord {
        id: gid(80),
        white: Some(pid(20)),
        black: Some(pid(1)),
        matchup: Some(Matchup::HumanHuman),
        mode: Some(Mode::Strict),
        rated: true,
        self_play: false,
        custom_start: false,
        start_fen: None,
        clock: None,
        white_clock_ms: None,
        black_clock_ms: None,
        status: GameStatus::Completed,
        result: Some(GameResult::WhiteWins),
        termination: Some("checkmate".into()),
        voided_by: None,
        eco: Some("C20".into()),
        opening_name: Some("King's Pawn".into()),
        started_at: Some(WallMs(550)),
        ended_at: Some(WallMs(650)),
        white_time_used_ms: Some(10),
        black_time_used_ms: Some(20),
        total_active_ms: Some(30),
        analysis_used: false,
        white_elo_before: Some(1200),
        white_elo_after: Some(1210),
        black_elo_before: Some(1200),
        black_elo_after: Some(1190),
        content_hash: Some("sha256:v1:eve".into()),
        journal_seq: 0,
    }
}

/// CT-ST-061: an import adds a Player and a game with all their rows in one transaction, the
/// ratings obey ELO-1 afterwards, and a verified `chess.db.pre-import-*` copy of the state
/// **before** the import exists.
#[test]
fn ct_st_061_an_import_inserts_players_games_and_rows_and_keeps_a_verified_copy() {
    let (dir, store) = rich();
    // Ann (1) needs the imported rating row for game 80 to be consistent: her history is not part
    // of this plan, so the plan only imports Eve's side.
    let mut plan = eve_plan();
    plan.players[0].ratings = points(20, 1210);
    let outcome = block_on(store.apply_import(plan)).unwrap();
    assert_eq!(
        (
            outcome.players_inserted,
            outcome.players_replaced,
            outcome.games_inserted,
            outcome.games_replaced
        ),
        (1, 0, 1, 0)
    );
    assert!(outcome.games_skipped_open.is_empty());

    let eve = block_on(store.get_player(pid(20))).unwrap();
    assert_eq!((eve.name.as_str(), eve.strict_elo), ("Eve", 1210));
    assert_eq!(
        block_on(store.get_preferences(pid(20))).unwrap().as_deref(),
        Some("{\"eve\":true}")
    );
    let game = block_on(store.get_game(gid(80))).unwrap();
    assert_eq!((game.white, game.black), (Some(pid(20)), Some(pid(1))));
    assert_eq!(game.content_hash.as_deref(), Some("sha256:v1:eve"));
    let moves = block_on(store.game_moves(gid(80))).unwrap();
    assert_eq!(moves, [imported_move(1), imported_move(2)]);
    assert_eq!(
        block_on(store.get_game_analysis(gid(80)))
            .unwrap()
            .evals
            .len(),
        1
    );
    assert_eq!(block_on(store.list_variations(gid(80))).unwrap().len(), 1);
    assert_eq!(
        count(
            dir.path(),
            "SELECT count(*) FROM game_tag WHERE value = 'Home'"
        ),
        1
    );
    assert_eq!(
        block_on(store.rating_history(pid(20), Track::Strict))
            .unwrap()
            .len(),
        2
    );
    assert!(
        block_on(store.check_rating_invariant(vec![pid(1), pid(2), pid(20)]))
            .unwrap()
            .is_empty()
    );

    // The copy: named like the SDD says, verified, and it holds the state before the import.
    let copies = pre_import_copies(dir.path());
    assert_eq!(
        copies.as_slice(),
        std::slice::from_ref(&outcome.pre_import_copy)
    );
    let name = outcome
        .pre_import_copy
        .file_name()
        .unwrap()
        .to_string_lossy()
        .into_owned();
    let stamp = name.strip_prefix("chess.db.pre-import-").unwrap();
    assert!(
        stamp.len() == 16 && stamp.ends_with('Z') && stamp.as_bytes()[8] == b'T',
        "{name}"
    );
    let copy = Connection::open(&outcome.pre_import_copy).unwrap();
    let check: String = copy
        .query_row("PRAGMA quick_check", [], |r| r.get(0))
        .unwrap();
    assert_eq!(check, "ok");
    let eves: i64 = copy
        .query_row("SELECT count(*) FROM player WHERE name = 'Eve'", [], |r| {
            r.get(0)
        })
        .unwrap();
    assert_eq!(eves, 0, "the copy is the state before the import");
}

/// CT-ST-061: the copy counts as a backup for the 24 h rule (CT-ST-082): the next start-up does
/// not write an automatic backup.
#[test]
fn ct_st_061_the_pre_import_copy_postpones_the_automatic_backup() {
    let (dir, store) = rich();
    block_on(store.apply_import(ImportPlan::default())).unwrap();
    block_on(store.deregister_process()).unwrap();
    drop(store);
    for entry in std::fs::read_dir(dir.path().join("backups")).unwrap() {
        std::fs::remove_file(entry.unwrap().path()).unwrap();
    }
    drop(open_in(dir.path()));
    assert_eq!(
        std::fs::read_dir(dir.path().join("backups"))
            .unwrap()
            .count(),
        0
    );
}

/// CT-ST-062: **Replace** swaps the stored Player and game for the imported ones, with the rows
/// that belong to them; rows of other games stay.
#[test]
fn ct_st_062_replace_swaps_the_player_and_the_game_with_their_rows() {
    let (dir, store) = rich();
    let mut bob = new_human(2, "Bobby");
    bob.strict_elo = 1300;
    bob.created_at = WallMs(123);
    let mut game = rich_game_record();
    game.id = gid(50);
    game.white = Some(pid(1));
    game.black = Some(pid(2));
    game.content_hash = Some("sha256:v1:replaced".into());
    game.white_elo_before = Some(1200);
    game.white_elo_after = Some(1210);
    game.black_elo_before = Some(1300);
    game.black_elo_after = Some(1290);
    let plan = ImportPlan {
        players: vec![PlayerImport {
            player: bob,
            preferences_json: Some("{\"replaced\":1}".into()),
            ratings: vec![
                RatingRow {
                    player: pid(2),
                    track: Track::Strict,
                    game: None,
                    rating_before: 1300,
                    rating_after: 1300,
                    k: 0,
                    at: WallMs(1),
                },
                RatingRow {
                    player: pid(2),
                    track: Track::Training,
                    game: None,
                    rating_before: 1200,
                    rating_after: 1200,
                    k: 0,
                    at: WallMs(1),
                },
            ],
            merge: Merge::Replace,
        }],
        games: vec![GameImport {
            game,
            moves: vec![imported_move(1)],
            evals: vec![],
            tags: vec![],
            variations: vec![],
            merge: Merge::Replace,
        }],
    };
    let before_other = count(
        dir.path(),
        "SELECT count(*) FROM move WHERE game_id = (SELECT id FROM game WHERE uuid = '00000000-0000-0000-0000-000000000033')",
    );
    let outcome = block_on(store.apply_import(plan)).unwrap();
    assert_eq!((outcome.players_replaced, outcome.games_replaced), (1, 1));
    assert_eq!(outcome.players_inserted + outcome.games_inserted, 0);

    let bob = block_on(store.get_player(pid(2))).unwrap();
    assert_eq!((bob.name.as_str(), bob.strict_elo), ("Bobby", 1300));
    assert_eq!(
        block_on(store.get_preferences(pid(2))).unwrap().as_deref(),
        Some("{\"replaced\":1}")
    );
    assert_eq!(
        block_on(store.rating_history(pid(2), Track::Strict))
            .unwrap()
            .len(),
        1
    );
    let game = block_on(store.get_game(gid(50))).unwrap();
    assert_eq!(game.content_hash.as_deref(), Some("sha256:v1:replaced"));
    assert_eq!(
        block_on(store.game_moves(gid(50))).unwrap(),
        [imported_move(1)]
    );
    assert!(
        block_on(store.get_game_analysis(gid(50)))
            .unwrap()
            .evals
            .is_empty(),
        "the old eval went with the old rows"
    );
    assert!(block_on(store.list_variations(gid(50))).unwrap().is_empty());
    assert_eq!(count(dir.path(), "SELECT count(*) FROM game_tag"), 0);
    // The other game is untouched.
    assert_eq!(
        count(
            dir.path(),
            "SELECT count(*) FROM move WHERE game_id = (SELECT id FROM game WHERE uuid = '00000000-0000-0000-0000-000000000033')"
        ),
        before_other
    );
    assert_eq!(
        count(
            dir.path(),
            "SELECT count(*) FROM game WHERE uuid = '00000000-0000-0000-0000-000000000032'"
        ),
        1
    );
}

/// CT-ST-062: **Keep both** is an `Insert` of a row with a new uuid and a suffixed name; both
/// identities exist afterwards.
#[test]
fn ct_st_062_keep_both_adds_a_second_identity_beside_the_first() {
    let (_dir, store) = rich();
    let outcome = block_on(store.apply_import(ImportPlan {
        players: vec![PlayerImport {
            player: new_human(21, "Bob (imported 2)"),
            preferences_json: None,
            ratings: vec![],
            merge: Merge::Insert,
        }],
        games: vec![],
    }));
    // A Player with no rating rows breaks ELO-1 (NoInitialPoint): the post-check refuses it.
    assert!(
        matches!(outcome, Err(StoreError::ImportInvariant { .. })),
        "{outcome:?}"
    );
    let ok = block_on(store.apply_import(ImportPlan {
        players: vec![PlayerImport {
            player: {
                let mut p = new_human(21, "Bob (imported 2)");
                p.strict_elo = 1200;
                p
            },
            preferences_json: None,
            ratings: vec![
                RatingRow {
                    player: pid(21),
                    track: Track::Strict,
                    game: None,
                    rating_before: 1200,
                    rating_after: 1200,
                    k: 0,
                    at: WallMs(1),
                },
                RatingRow {
                    player: pid(21),
                    track: Track::Training,
                    game: None,
                    rating_before: 1200,
                    rating_after: 1200,
                    k: 0,
                    at: WallMs(1),
                },
            ],
            merge: Merge::Insert,
        }],
        games: vec![],
    }))
    .unwrap();
    assert_eq!(ok.players_inserted, 1);
    let both =
        block_on(store.find_name_conflicts(vec!["Bob".into(), "Bob (imported 2)".into()])).unwrap();
    assert_eq!(both.len(), 2);
}

/// CT-ST-062 / architecture 7.4 point 5: a game that is open in a front-end is never replaced:
/// it is skipped and reported, and the rest of the plan still applies.
#[test]
fn ct_st_062_a_game_that_is_open_is_skipped_and_reported() {
    let (dir, store) = rich();
    let journal = store.journal().unwrap();
    let (held, _) = block_on(journal.open_for_resume(&store, &gid(51))).unwrap();
    let before_moves = block_on(store.game_moves(gid(51))).unwrap();
    let mut game = rich_game_record();
    game.id = gid(51);
    game.white = Some(pid(1));
    game.black = Some(pid(10));
    game.matchup = Some(Matchup::HumanComputer);
    let mut plan = eve_plan();
    plan.games.push(GameImport {
        game,
        moves: vec![imported_move(1), imported_move(2), imported_move(3)],
        evals: vec![],
        tags: vec![],
        variations: vec![],
        merge: Merge::Replace,
    });
    let outcome = block_on(store.apply_import(plan)).unwrap();
    assert_eq!(outcome.games_skipped_open, [gid(51)]);
    assert_eq!((outcome.games_inserted, outcome.games_replaced), (1, 0));
    assert_eq!(block_on(store.game_moves(gid(51))).unwrap(), before_moves);
    assert_eq!(
        count(
            dir.path(),
            "SELECT count(*) FROM game WHERE uuid = '00000000-0000-0000-0000-000000000050'"
        ),
        1
    );
    drop(held);
}

/// CT-ST-063: the post-check. A Player whose imported ratings do not add up to the stored rating
/// breaks ELO-1: `ImportInvariant{check}` names the Player, nothing is written, the pre-import
/// copy exists.
#[test]
fn ct_st_063_a_rating_that_breaks_the_invariant_rolls_the_whole_import_back() {
    let (dir, store) = rich();
    let before = dump(dir.path());
    let mut plan = eve_plan();
    plan.players[0].player.strict_elo = 1500; // the history ends at 1210
    let err = block_on(store.apply_import(plan)).unwrap_err();
    match err {
        StoreError::ImportInvariant { check } => {
            assert_eq!(check.player, pid(20));
            assert_eq!(check.track, Track::Strict);
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(dump(dir.path()), before, "nothing was written");
    assert_eq!(pre_import_copies(dir.path()).len(), 1);
}

/// CT-ST-063: any error in the middle of the plan rolls back everything before it, whichever
/// table it was in.
#[test]
fn ct_st_063_a_failure_in_the_middle_rolls_back_the_players_before_it() {
    let (dir, store) = rich();
    let before = dump(dir.path());
    let mut plan = eve_plan();
    plan.games[0].game.black = Some(pid(77)); // a Player that exists nowhere
    let err = block_on(store.apply_import(plan)).unwrap_err();
    assert!(matches!(err, StoreError::NotFound { .. }), "{err:?}");
    assert_eq!(dump(dir.path()), before);
}

/// CT-ST-063: the typed errors of a stale plan: a name or roster index that is taken, an insert
/// of a uuid that exists, a replace of one that does not.
#[test]
fn ct_st_063_a_stale_plan_is_refused_with_a_typed_error_and_changes_nothing() {
    let (dir, store) = rich();
    let before = dump(dir.path());
    let attempt = |plan: ImportPlan| block_on(store.apply_import(plan)).unwrap_err();

    let mut taken_name = eve_plan();
    taken_name.players[0].player.name = "Bob".into();
    assert!(matches!(attempt(taken_name), StoreError::NameTaken));

    let mut exists = eve_plan();
    exists.players[0].player.id = pid(1);
    exists.players[0].ratings = points(1, 1210);
    assert!(matches!(attempt(exists), StoreError::InvariantViolated));

    let mut missing = eve_plan();
    missing.players[0].merge = Merge::Replace;
    assert!(matches!(attempt(missing), StoreError::NotFound { .. }));

    let mut roster = eve_plan();
    roster.players[0].player.kind = chess_domain::PlayerKind::Computer;
    roster.players[0].player.computer = block_on(store.get_player(pid(10))).unwrap().computer;
    assert!(matches!(attempt(roster), StoreError::RosterIndexTaken));

    assert_eq!(dump(dir.path()), before);
}

/// CT-ST-063: an unfinished imported game takes the slot rows of its Players; a slot that another
/// game holds refuses the import (the caller imports such a game review-only).
#[test]
fn ct_st_063_an_unfinished_game_takes_slots_and_a_held_slot_refuses_it() {
    let (dir, store) = rich();
    let before = dump(dir.path());
    // Game 51 (Ann strict) holds Ann's strict slot: an unfinished game of Ann strict conflicts.
    let mut plan = eve_plan();
    plan.games[0].game.status = chess_domain::GameStatus::InProgress;
    plan.games[0].game.result = None;
    plan.games[0].game.termination = None;
    plan.games[0].game.ended_at = None;
    plan.games[0].game.content_hash = None;
    plan.games[0].game.white_elo_before = None;
    plan.games[0].game.white_elo_after = None;
    plan.games[0].game.black_elo_before = None;
    plan.games[0].game.black_elo_after = None;
    plan.games[0].game.white_time_used_ms = None;
    plan.games[0].game.black_time_used_ms = None;
    plan.games[0].game.total_active_ms = None;
    plan.players[0].ratings = points(20, 1210)[..2].to_vec();
    plan.players[0].player.strict_elo = 1200;
    let err = block_on(store.apply_import(plan.clone())).unwrap_err();
    assert!(matches!(err, StoreError::SlotTaken { .. }), "{err:?}");
    assert_eq!(dump(dir.path()), before);

    // Finish game 51's slot first (abort it), then the same plan applies and holds the slots.
    raw(dir.path())
        .execute("DELETE FROM unfinished_slot", [])
        .unwrap();
    let outcome = block_on(store.apply_import(plan)).unwrap();
    assert_eq!(outcome.games_inserted, 1);
    assert_eq!(
        count(
            dir.path(),
            "SELECT count(*) FROM unfinished_slot WHERE game_id = (SELECT id FROM game WHERE uuid = '00000000-0000-0000-0000-000000000050')"
        ),
        2
    );
}

/// 3.11.9: an import is exclusive. Another live process refuses it (`Exclusive{Import}`) before
/// anything is written, not even the pre-import copy.
#[test]
fn an_import_is_refused_while_another_process_is_live() {
    let (dir, store) = rich();
    raw(dir.path())
        .execute(
            "INSERT INTO process_heartbeat VALUES (?1, 'test', ?2)",
            rusqlite::params![format!("server:{}", std::process::id()), now_ms()],
        )
        .unwrap();
    let before = dump(dir.path());
    let err = block_on(store.apply_import(eve_plan())).unwrap_err();
    assert!(
        matches!(
            err,
            StoreError::Exclusive {
                reason: ExclusiveReason::Import
            }
        ),
        "{err:?}"
    );
    assert_eq!(dump(dir.path()), before);
    assert!(pre_import_copies(dir.path()).is_empty());
}

fn now_ms() -> i64 {
    i64::try_from(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis(),
    )
    .unwrap()
}

/// 3.11.9: "replay pending journals" first. A journal record that no one applied is in the
/// database, and in the pre-import copy, when the import runs.
#[test]
fn pending_journals_are_replayed_before_the_copy_and_the_import() {
    let (dir, store) = rich();
    // Game 51: append a move to its journal with no lock held and no apply.
    let (writer, _) = block_on(store.journal().unwrap().open_for_resume(&store, &gid(51))).unwrap();
    let writer = writer.unwrap();
    append(&writer, 12_000, common::jb::mv(1));
    drop(writer);
    assert_eq!(block_on(store.game_moves(gid(51))).unwrap().len(), 1);
    let outcome = block_on(store.apply_import(ImportPlan::default())).unwrap();
    assert_eq!(block_on(store.game_moves(gid(51))).unwrap().len(), 2);
    let copy = Connection::open(&outcome.pre_import_copy).unwrap();
    let moves: i64 = copy
        .query_row(
            "SELECT count(*) FROM move WHERE game_id = (SELECT id FROM game WHERE uuid = '00000000-0000-0000-0000-000000000033')",
            [],
            |r| r.get(0),
        )
        .unwrap();
    let _ = dir;
    assert_eq!(moves, 2, "the copy was taken after the replay");
}

/// Two imports in one second get two different copy names; neither replaces the other.
#[test]
fn two_pre_import_copies_never_replace_each_other() {
    let (dir, store) = rich();
    let a = block_on(store.apply_import(ImportPlan::default()))
        .unwrap()
        .pre_import_copy;
    let b = block_on(store.apply_import(ImportPlan::default()))
        .unwrap()
        .pre_import_copy;
    assert_ne!(a, b);
    assert_eq!(pre_import_copies(dir.path()).len(), 2);
}

/// An export followed by an import of the same rows into an empty store gives the same rows
/// (the round trip of the typed rows).
#[test]
fn an_exported_snapshot_imports_into_a_fresh_store_unchanged() {
    let (_dir, store) = rich();
    let snapshot = block_on(store.export_snapshot(BARRIER)).unwrap();
    let ratings = snapshot.ratings().unwrap();
    let prefs = snapshot.preferences().unwrap();
    let players: Vec<PlayerImport> = snapshot
        .players()
        .unwrap()
        .into_iter()
        .map(|player| PlayerImport {
            preferences_json: prefs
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
        .collect();
    let mut games = Vec::new();
    for game in snapshot.games().unwrap() {
        let id = game.id;
        if game.status == chess_domain::GameStatus::InProgress {
            continue; // the unfinished game needs its slots: covered by its own test
        }
        games.push(GameImport {
            moves: snapshot.moves(id).unwrap(),
            evals: snapshot.evals(id).unwrap(),
            tags: snapshot.tags(id).unwrap(),
            variations: snapshot.variations(id).unwrap(),
            game,
            merge: Merge::Insert,
        });
    }
    let plan = ImportPlan { players, games };

    let fresh = TempDir::new().unwrap();
    let target = open_in(fresh.path()).store;
    let outcome = block_on(target.apply_import(plan)).unwrap();
    assert_eq!((outcome.players_inserted, outcome.games_inserted), (3, 1));
    let again = block_on(target.export_snapshot(BARRIER)).unwrap();
    assert_eq!(again.players().unwrap(), snapshot.players().unwrap());
    // The history of each Player is the same, in the same order (the global append order is not).
    for player in [1u128, 2, 10] {
        let of = |s: &chess_store::ExportSnapshot| -> Vec<RatingRow> {
            s.ratings()
                .unwrap()
                .into_iter()
                .filter(|r| r.player == pid(player))
                .collect()
        };
        assert_eq!(of(&again), of(&snapshot), "player {player}");
    }
    assert_eq!(
        again.preferences().unwrap(),
        snapshot.preferences().unwrap()
    );
    assert_eq!(
        again.moves(gid(50)).unwrap(),
        snapshot.moves(gid(50)).unwrap()
    );
    assert_eq!(
        again.evals(gid(50)).unwrap(),
        snapshot.evals(gid(50)).unwrap()
    );
    assert_eq!(
        again.tags(gid(50)).unwrap(),
        snapshot.tags(gid(50)).unwrap()
    );
    let a = again.games().unwrap();
    let b: Vec<_> = snapshot
        .games()
        .unwrap()
        .into_iter()
        .filter(|g| g.id == gid(50))
        .collect();
    assert_eq!(a, b);
}

/// Replace keeps the name of the replaced Player without a `NameTaken` against itself.
#[test]
fn ct_st_062_a_replace_may_keep_the_players_own_name() {
    let (_dir, store) = rich();
    let snapshot = block_on(store.export_snapshot(BARRIER)).unwrap();
    let bob = snapshot
        .players()
        .unwrap()
        .into_iter()
        .find(|p| p.id == pid(2))
        .unwrap();
    let ratings: Vec<RatingRow> = snapshot
        .ratings()
        .unwrap()
        .into_iter()
        .filter(|r| r.player == pid(2))
        .collect();
    let outcome = block_on(store.apply_import(ImportPlan {
        players: vec![PlayerImport {
            player: bob,
            preferences_json: Some("{\"kept\":1}".into()),
            ratings,
            merge: Merge::Replace,
        }],
        games: vec![],
    }))
    .unwrap();
    assert_eq!(outcome.players_replaced, 1);
    assert_eq!(
        block_on(store.get_preferences(pid(2))).unwrap().as_deref(),
        Some("{\"kept\":1}")
    );
}

/// A replace never turns a human into a computer (or the reverse).
#[test]
fn ct_st_062_a_replace_cannot_change_the_kind_of_a_player() {
    let (dir, store) = rich();
    let before = dump(dir.path());
    let mut as_computer = block_on(store.get_player(pid(10))).unwrap();
    as_computer.id = pid(2);
    as_computer.name = "Bob".into();
    let err = block_on(store.apply_import(ImportPlan {
        players: vec![PlayerImport {
            player: as_computer,
            preferences_json: None,
            ratings: vec![],
            merge: Merge::Replace,
        }],
        games: vec![],
    }))
    .unwrap_err();
    assert!(matches!(err, StoreError::InvariantViolated), "{err:?}");
    assert_eq!(dump(dir.path()), before);
}

/// A plan row that names another Player's rating row, a game's tag of another game, and a
/// computer without its profile are refused (the plan is internally inconsistent).
#[test]
fn ct_st_063_an_inconsistent_plan_is_refused() {
    let (dir, store) = rich();
    let before = dump(dir.path());
    let mut wrong_owner = eve_plan();
    wrong_owner.players[0].ratings[0].player = pid(1);
    let mut wrong_tag = eve_plan();
    wrong_tag.games[0].tags[0].game = gid(50);
    let mut no_profile = eve_plan();
    no_profile.players[0].player.kind = chess_domain::PlayerKind::Computer;
    for plan in [wrong_owner, wrong_tag, no_profile] {
        let err = block_on(store.apply_import(plan)).unwrap_err();
        assert!(matches!(err, StoreError::InvariantViolated), "{err:?}");
    }
    assert_eq!(dump(dir.path()), before);
}
