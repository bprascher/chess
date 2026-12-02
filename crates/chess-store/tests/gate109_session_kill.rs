//! GATE-109 session-sequence kill points. Each test drives the Store boundary the app uses
//! after it has durably appended GameEnd, or after reset commits but before it appends Voided.
#![cfg(feature = "test-support")]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "integration-test harness helpers abort a failing fixture"
)]

use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, mpsc};
use std::time::Duration;

use chess_domain::{Category, GameId, GameResult, GameStatus, Matchup, Mode, PlayerId, WallMs};
use chess_store::fault::{FaultPlan, KILL_MARKER};
use chess_store::journal::format::{
    EndReason, GameEndPayload, JournalRecord, Payload, SeatKind, StartPayload, UuidText,
    VoidReason, VoidedPayload,
};
use chess_store::journal::{JournalWriter, RecoveryOutcome};
use chess_store::{DataDir, FinalizeRequest, NewGame, NewPlayer, Store, StoreOptions, VoidSpec};
use rusqlite::Connection;
use tempfile::TempDir;
use uuid::Uuid;

const ENV_DIR: &str = "CHESS_STORE_GATE109_SESSION_DIR";
const ENV_PLAN: &str = "CHESS_STORE_GATE109_SESSION_PLAN";
const ENV_SCENARIO: &str = "CHESS_STORE_GATE109_SESSION_SCENARIO";
const GAME: u128 = 1;
const WHITE: u128 = 1;
const BLACK: u128 = 2;
const STARTED_AT: i64 = 5_001;
const ENDED_AT: i64 = 9_000;
const HASH: &str = "sha256:v1:gate109";

fn block_on<F: std::future::Future>(future: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap()
        .block_on(future)
}

fn options(dir: &Path) -> StoreOptions {
    StoreOptions::new(DataDir::new(dir)).with_clock(Arc::new(|| 10_000))
}

fn open_store(dir: &Path) -> chess_store::OpenedStore {
    block_on(Store::open(options(dir))).unwrap()
}

fn player(n: u128, name: &str) -> NewPlayer {
    NewPlayer {
        id: PlayerId::from_uuid(Uuid::from_u128(n)),
        name: name.to_owned(),
        start_category: Category::Novice,
        strict_elo: 1200,
        training_elo: 1200,
        preferences_json: "{\"v\":1}".to_owned(),
    }
}

fn game_id() -> GameId {
    GameId::from_uuid(Uuid::from_u128(GAME))
}

fn new_game() -> NewGame {
    NewGame {
        id: game_id(),
        white: PlayerId::from_uuid(Uuid::from_u128(WHITE)),
        black: PlayerId::from_uuid(Uuid::from_u128(BLACK)),
        matchup: Matchup::HumanHuman,
        mode: Mode::Strict,
        rated: true,
        start_fen: None,
        clock: None,
        started_at: WallMs(STARTED_AT),
    }
}

fn create_fixture(dir: &Path) {
    let store = open_store(dir).store;
    block_on(store.register_player(player(WHITE, "Ann"))).unwrap();
    block_on(store.register_player(player(BLACK, "Bob"))).unwrap();
    block_on(store.start_game(new_game())).unwrap();
    block_on(store.deregister_process()).unwrap();
}

fn start_payload() -> Payload {
    Payload::Start(StartPayload {
        game: UuidText(Uuid::from_u128(GAME)),
        white: UuidText(Uuid::from_u128(WHITE)),
        black: UuidText(Uuid::from_u128(BLACK)),
        white_kind: SeatKind::Human,
        black_kind: SeatKind::Human,
        matchup: "hh".into(),
        mode: "strict".into(),
        custom_start: false,
        start_fen: None,
        clock_spec: None,
        rated: true,
        self_play: false,
    })
}

fn end_payload() -> Payload {
    Payload::GameEnd(GameEndPayload {
        result: "1-0".into(),
        reason: EndReason::Checkmate,
        ended_at: ENDED_AT,
        eco: None,
        opening_name: None,
        analysis_used: false,
        content_hash: HASH.into(),
        white_time_used_ms: 111,
        black_time_used_ms: 222,
        total_active_ms: 333,
    })
}

fn voided_payload() -> Payload {
    Payload::Voided(VoidedPayload {
        reason: VoidReason::Reset,
        reset_player: Some(UuidText(Uuid::from_u128(WHITE))),
        content_hash: HASH.into(),
        ended_at: 10_000,
    })
}

fn append(writer: &JournalWriter, wall_ms: i64, payload: Payload) -> JournalRecord {
    let mut record = JournalRecord {
        seq: 0,
        wall_ms,
        payload,
    };
    record.seq = block_on(writer.append(record.clone())).unwrap();
    record
}

fn journal_path(dir: &Path) -> PathBuf {
    dir.join("journal")
        .join(format!("{}.jnl", Uuid::from_u128(GAME).hyphenated()))
}

fn done_path(dir: &Path) -> PathBuf {
    dir.join("journal/done")
        .join(format!("{}.jnl", Uuid::from_u128(GAME).hyphenated()))
}

fn finalize_request(final_journal_seq: u64) -> FinalizeRequest {
    FinalizeRequest {
        game: game_id(),
        result: GameResult::WhiteWins,
        termination: "checkmate".into(),
        ended_at: WallMs(ENDED_AT),
        white_time_used_ms: 111,
        black_time_used_ms: 222,
        total_active_ms: 333,
        eco: None,
        opening_name: None,
        analysis_used: false,
        content_hash: HASH.into(),
        final_journal_seq,
    }
}

fn child_prepare_game(store: &Store) -> JournalWriter {
    let writer = store.journal().unwrap().create(&game_id()).unwrap();
    let start = append(&writer, STARTED_AT, start_payload());
    block_on(store.apply_records(game_id(), vec![start])).unwrap();
    writer
}

#[test]
fn gate109_session_kill_child_entry() {
    let Ok(dir) = std::env::var(ENV_DIR) else {
        return;
    };
    let dir = PathBuf::from(dir);
    let plan = FaultPlan::parse(&std::env::var(ENV_PLAN).expect("plan")).expect("plan syntax");
    let _guard = plan.install(&dir).expect("registered failpoint");
    let scenario = std::env::var(ENV_SCENARIO).expect("scenario");
    let store = open_store(&dir).store;
    let writer = child_prepare_game(&store);

    match scenario.as_str() {
        "finalize_after_journal_end" | "finalize_after_commit" => {
            let end = append(&writer, ENDED_AT, end_payload());
            eprintln!("CHILD ACK GameEnd seq={}", end.seq);
            let _ = block_on(store.finalize_game(finalize_request(end.seq)));
            writer.close_final().unwrap();
        }
        "reset_after_commit" => {
            block_on(store.reset_player(
                PlayerId::from_uuid(Uuid::from_u128(WHITE)),
                vec![VoidSpec {
                    game: game_id(),
                    content_hash: HASH.into(),
                }],
                "{}".into(),
            ))
            .unwrap();
            // The production call site is before the caller can append Voided.
            let voided = append(&writer, 10_001, voided_payload());
            block_on(store.apply_records(game_id(), vec![voided])).unwrap();
            writer.close_final().unwrap();
        }
        other => panic!("unknown scenario {other}"),
    }
    eprintln!("CHILD SURVIVED target failpoint");
}

fn kill_at(dir: &Path, scenario: &str, failpoint: &str) {
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "gate109_session_kill_child_entry",
            "--nocapture",
            "--test-threads=1",
        ])
        .env(ENV_DIR, dir)
        .env(ENV_PLAN, format!("{failpoint}=kill"))
        .env(ENV_SCENARIO, scenario)
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let stderr = child.stderr.take().unwrap();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(stderr).lines().map_while(Result::ok) {
            if let Some(hit) = line.strip_prefix(&format!("{KILL_MARKER} ")) {
                let _ = tx.send(hit.to_owned());
                return;
            }
        }
    });
    match rx.recv_timeout(Duration::from_secs(60)) {
        Ok(hit) => {
            assert_eq!(hit, failpoint);
            child.kill().unwrap();
            let _ = child.wait().unwrap();
        }
        Err(mpsc::RecvTimeoutError::Disconnected) => {
            let status = child.wait().unwrap();
            panic!("child ended before {failpoint} (status {status})");
        }
        Err(mpsc::RecvTimeoutError::Timeout) => {
            let _ = child.kill();
            let _ = child.wait();
            panic!("child did not reach {failpoint} within 60 s");
        }
    }
}

fn db_count(dir: &Path, sql: &str) -> i64 {
    Connection::open(dir.join("chess.db"))
        .unwrap()
        .query_row(sql, [], |row| row.get(0))
        .unwrap()
}

fn game_status(store: &Store) -> GameStatus {
    block_on(store.get_game(game_id())).unwrap().status
}

#[test]
fn kill_after_journal_game_end_recovers_and_finalizes_once() {
    let dir = TempDir::new().unwrap();
    create_fixture(dir.path());
    kill_at(
        dir.path(),
        "finalize_after_journal_end",
        "finalize.after_journal_end",
    );
    let journal_bytes = fs::read(journal_path(dir.path())).unwrap();

    let opened = open_store(dir.path());
    assert_eq!(
        opened.report.recovery.outcome_of(game_id()),
        Some(&RecoveryOutcome::Finalized)
    );
    assert_eq!(game_status(&opened.store), GameStatus::Completed);
    assert_eq!(
        db_count(
            dir.path(),
            "SELECT count(*) FROM rating_history WHERE game_id IS NOT NULL"
        ),
        2
    );
    assert!(!journal_path(dir.path()).exists());
    assert_eq!(fs::read(done_path(dir.path())).unwrap(), journal_bytes);
    drop(opened);

    let reopened = open_store(dir.path());
    assert!(reopened.report.recovery.games.is_empty());
    assert_eq!(game_status(&reopened.store), GameStatus::Completed);
    assert_eq!(
        db_count(
            dir.path(),
            "SELECT count(*) FROM rating_history WHERE game_id IS NOT NULL"
        ),
        2
    );
}

#[test]
fn kill_after_finalize_commit_closes_the_leftover_journal_once() {
    let dir = TempDir::new().unwrap();
    create_fixture(dir.path());
    kill_at(
        dir.path(),
        "finalize_after_commit",
        "finalize.after_commit_before_rename",
    );
    let journal_bytes = fs::read(journal_path(dir.path())).unwrap();

    let opened = open_store(dir.path());
    assert_eq!(
        opened.report.recovery.outcome_of(game_id()),
        Some(&RecoveryOutcome::ClosedLeftover)
    );
    assert_eq!(game_status(&opened.store), GameStatus::Completed);
    assert_eq!(
        db_count(
            dir.path(),
            "SELECT count(*) FROM rating_history WHERE game_id IS NOT NULL"
        ),
        2
    );
    assert!(!journal_path(dir.path()).exists());
    assert_eq!(fs::read(done_path(dir.path())).unwrap(), journal_bytes);
    drop(opened);

    let reopened = open_store(dir.path());
    assert!(reopened.report.recovery.games.is_empty());
    assert_eq!(game_status(&reopened.store), GameStatus::Completed);
    assert_eq!(
        db_count(
            dir.path(),
            "SELECT count(*) FROM rating_history WHERE game_id IS NOT NULL"
        ),
        2
    );
}

#[test]
fn kill_after_reset_commit_reports_missing_voided_record_without_repeating_reset() {
    let dir = TempDir::new().unwrap();
    create_fixture(dir.path());
    kill_at(
        dir.path(),
        "reset_after_commit",
        "reset.after_commit_before_voided_record",
    );
    let journal = journal_path(dir.path());
    let bytes_at_kill = fs::read(&journal).unwrap();

    let opened = open_store(dir.path());
    assert_eq!(
        opened.report.recovery.outcome_of(game_id()),
        Some(&RecoveryOutcome::NeedsRecord)
    );
    assert_eq!(game_status(&opened.store), GameStatus::Voided);
    assert!(journal.exists());
    assert_eq!(fs::read(&journal).unwrap(), bytes_at_kill);
    assert_eq!(
        db_count(
            dir.path(),
            "SELECT count(*) FROM rating_history WHERE game_id IS NULL"
        ),
        6
    );
    drop(opened);

    let reopened = open_store(dir.path());
    assert_eq!(
        reopened.report.recovery.outcome_of(game_id()),
        Some(&RecoveryOutcome::NeedsRecord)
    );
    assert_eq!(game_status(&reopened.store), GameStatus::Voided);
    assert_eq!(fs::read(&journal).unwrap(), bytes_at_kill);
    assert_eq!(
        db_count(
            dir.path(),
            "SELECT count(*) FROM rating_history WHERE game_id IS NULL"
        ),
        6
    );
}
