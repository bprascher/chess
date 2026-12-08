//! Life-cycle tests (the Core half of UT-APP-41 and UT-APP-42, CT-APP-35 and CT-APP-36).

use super::*;
use std::sync::Mutex as SyncMutex;
use std::sync::Weak;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicUsize, Ordering};

use chess_domain::{
    Category, GameId, GameSetup, Matchup, Mode, MonoMs, PlayerId, PlayerKind, Seat, Stamp,
    StartPosition, WallMs,
};
use chess_engine::{AnalysisPriority, EngineError, EnginePersonality, FakeBehavior, FakeEngine};
use chess_rules::{Move, Side};
use chess_store::{
    DataDir, GameAnalysis, GameRecord, MoveEvalRow, MoveRow, NewPlayer, StoreOptions,
};
use tempfile::TempDir;

use crate::analysis::worker::TokioClock;
use crate::protocol::{FrontEndSession, Query, QueryFailure, Reply};
use crate::seams::{AppEngine, EngineShutdownHandle};
use crate::setup::{GameSetupService, StartOutcome};

const WALL: i64 = 1_700_000_000_000;
const SOON: Duration = Duration::from_secs(3);

struct TestTime;

impl TimeSource for TestTime {
    fn mono(&self) -> MonoMs {
        MonoMs(10)
    }

    fn wall(&self) -> WallMs {
        WallMs(WALL)
    }
}

/// What the tests observe and steer.
struct Probe {
    engine: FakeEngine,
    engine_missing: AtomicBool,
    engine_requests: AtomicUsize,
    pool_shutdowns: AtomicUsize,
    break_pool_shutdown: AtomicBool,
    /// At pool shutdown: (worker store references left, Store still held).
    at_pool_shutdown: SyncMutex<Option<(usize, bool)>>,
    worker_store: SyncMutex<Weak<GatedStore>>,
    claims: AtomicUsize,
    /// Holds the last enqueue call (the end of readiness) while `false`.
    ready_gate: watch::Sender<bool>,
    claim_gate: watch::Sender<bool>,
    break_readiness: AtomicBool,
    break_session_time: AtomicBool,
    readiness_waiters: AtomicUsize,
    wall: Arc<AtomicI64>,
    /// One reference per live clock closure: the probe's own, plus those of Stores and options.
    store_token: Arc<()>,
}

impl Probe {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            engine: FakeEngine::first_legal(),
            engine_missing: AtomicBool::new(false),
            engine_requests: AtomicUsize::new(0),
            pool_shutdowns: AtomicUsize::new(0),
            break_pool_shutdown: AtomicBool::new(false),
            at_pool_shutdown: SyncMutex::new(None),
            worker_store: SyncMutex::new(Weak::new()),
            claims: AtomicUsize::new(0),
            ready_gate: watch::Sender::new(true),
            claim_gate: watch::Sender::new(true),
            break_readiness: AtomicBool::new(false),
            break_session_time: AtomicBool::new(false),
            readiness_waiters: AtomicUsize::new(0),
            wall: Arc::new(AtomicI64::new(WALL)),
            store_token: Arc::new(()),
        })
    }

    fn claims(&self) -> usize {
        self.claims.load(Ordering::SeqCst)
    }

    fn store_held(&self) -> bool {
        Arc::strong_count(&self.store_token) > 1
    }
}

impl TimeSource for Probe {
    fn mono(&self) -> MonoMs {
        assert!(
            !self.break_session_time.load(Ordering::SeqCst),
            "injected session failure while taking the shutdown stamp"
        );
        TestTime.mono()
    }

    fn wall(&self) -> WallMs {
        TestTime.wall()
    }
}

#[derive(Clone)]
struct TestEngines(Arc<Probe>);

impl EngineFactory for TestEngines {
    fn computer_side(
        &self,
        _game: GameId,
        _side: Side,
        _personality: EnginePersonality,
    ) -> Result<AppEngine, EngineError> {
        Ok(AppEngine::Fake(Arc::new(self.0.engine.clone())))
    }

    fn analysis(&self, _priority: AnalysisPriority) -> Result<AppEngine, EngineError> {
        self.0.engine_requests.fetch_add(1, Ordering::SeqCst);
        if self.0.engine_missing.load(Ordering::SeqCst) {
            Err(EngineError::BinaryMissing)
        } else {
            Ok(AppEngine::Fake(Arc::new(self.0.engine.clone())))
        }
    }

    fn shutdown_handle(&self) -> EngineShutdownHandle {
        let probe = Arc::clone(&self.0);
        EngineShutdownHandle::new(async move {
            let workers = probe.worker_store.lock().unwrap().strong_count();
            *probe.at_pool_shutdown.lock().unwrap() = Some((workers, probe.store_held()));
            probe.pool_shutdowns.fetch_add(1, Ordering::SeqCst);
            assert!(
                !probe.break_pool_shutdown.load(Ordering::SeqCst),
                "injected pool shutdown failure"
            );
        })
    }
}

struct GatedStore {
    store: Store,
    probe: Arc<Probe>,
}

async fn open_gate(gate: &watch::Sender<bool>) {
    let _ = gate.subscribe().wait_for(|open| *open).await;
}

impl WorkerStore for GatedStore {
    async fn enqueue_failed_once_per_start(&self) -> Result<u32, StoreError> {
        assert!(
            !self.probe.break_readiness.load(Ordering::SeqCst),
            "injected readiness failure"
        );
        self.store.enqueue_failed_once_per_start().await
    }

    async fn enqueue_unevaluated_games(&self) -> Result<u32, StoreError> {
        self.probe.readiness_waiters.fetch_add(1, Ordering::SeqCst);
        open_gate(&self.probe.ready_gate).await;
        self.store.enqueue_unevaluated_games().await
    }

    async fn claim_job(&self, owner: String) -> Result<Option<GameId>, StoreError> {
        self.probe.claims.fetch_add(1, Ordering::SeqCst);
        open_gate(&self.probe.claim_gate).await;
        self.store.claim_job(owner).await
    }

    async fn job_heartbeat(&self, game: GameId, owner: String) -> Result<(), StoreError> {
        self.store.job_heartbeat(game, owner).await
    }

    async fn complete_job(&self, game: GameId, owner: String) -> Result<(), StoreError> {
        self.store.complete_job(game, owner).await
    }

    async fn fail_job(&self, game: GameId, owner: String) -> Result<(), StoreError> {
        self.store.fail_job(game, owner).await
    }

    async fn upsert_move_eval(&self, eval: MoveEvalRow) -> Result<(), StoreError> {
        self.store.upsert_move_eval(eval).await
    }

    async fn get_game(&self, game: GameId) -> Result<GameRecord, StoreError> {
        self.store.get_game(game).await
    }

    async fn game_moves(&self, game: GameId) -> Result<Vec<MoveRow>, StoreError> {
        self.store.game_moves(game).await
    }

    async fn get_game_analysis(&self, game: GameId) -> Result<GameAnalysis, StoreError> {
        self.store.get_game_analysis(game).await
    }
}

struct TestHost {
    data: DataDir,
    probe: Arc<Probe>,
    kind: &'static str,
    build: &'static str,
    seed: u32,
    /// CT-APP-39: both cores wait in `roster_seed()` until the other is there too.
    roster_meet: Option<Arc<AtomicUsize>>,
}

fn options(data: &DataDir, probe: &Probe, kind: &str, build: &str) -> StoreOptions {
    let (wall, token) = (Arc::clone(&probe.wall), Arc::clone(&probe.store_token));
    StoreOptions::new(data.clone())
        .with_process(kind, build)
        .with_clock(Arc::new(move || {
            let _held = &token;
            wall.load(Ordering::SeqCst)
        }))
}

impl Host for TestHost {
    type Engine = TestEngines;
    type WorkerStore = GatedStore;
    type Clock = TokioClock;

    fn store_options(&self) -> StoreOptions {
        options(&self.data, &self.probe, self.kind, self.build)
    }

    fn time(&self) -> Arc<dyn TimeSource> {
        self.probe.clone()
    }

    fn roster_seed(&self) -> Result<RosterSeed, LifecycleError> {
        if let Some(arrived) = &self.roster_meet {
            arrived.fetch_add(1, Ordering::SeqCst);
            let started = std::time::Instant::now();
            while arrived.load(Ordering::SeqCst) < 2 {
                assert!(started.elapsed() < SOON, "the other core never arrived");
                std::thread::yield_now();
            }
        }
        Ok(RosterSeed::new(self.seed))
    }

    fn engine(&self) -> Result<TestEngines, LifecycleError> {
        Ok(TestEngines(Arc::clone(&self.probe)))
    }

    fn worker_store(&self, store: Store) -> Arc<GatedStore> {
        let worker = Arc::new(GatedStore {
            store,
            probe: Arc::clone(&self.probe),
        });
        *self.probe.worker_store.lock().unwrap() = Arc::downgrade(&worker);
        worker
    }

    fn worker_clock(&self) -> Arc<TokioClock> {
        Arc::new(TokioClock::new())
    }
}

fn host(directory: &TempDir, probe: &Arc<Probe>) -> TestHost {
    TestHost {
        data: DataDir::new(directory.path().join("data")),
        probe: Arc::clone(probe),
        kind: "cli",
        build: "test-build",
        seed: 42,
        roster_meet: None,
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn ct_app_39_two_cores_opening_a_new_directory_together_store_one_roster() {
    let directory = TempDir::new().unwrap();
    let meet = Arc::new(AtomicUsize::new(0));
    let probes = [Probe::new(), Probe::new()];
    let [first, second] = [(1, &probes[0]), (2, &probes[1])].map(|(seed, probe)| {
        let mut host = host(&directory, probe);
        host.seed = seed;
        host.roster_meet = Some(Arc::clone(&meet));
        tokio::spawn(Lifecycle::open(host))
    });
    let (first, second) = tokio::join!(first, second);
    let cores = [first, second].map(|core| core.expect("task").expect("core opens"));
    assert_eq!(meet.load(Ordering::SeqCst), 2, "both reached the insert");
    for core in &cores {
        assert_eq!(core.phase(), Phase::Ready);
    }
    let store = plain_store(&directory, &probes[0]).await;
    assert_eq!(
        store.roster_indexes().await.unwrap(),
        (0..25).collect::<Vec<_>>()
    );
    drop(store);
    for core in cores {
        core.shutdown(SOON).await;
    }
}

async fn open(directory: &TempDir, probe: &Arc<Probe>) -> Lifecycle<TestHost> {
    Lifecycle::open(host(directory, probe))
        .await
        .expect("core opens")
}

async fn plain_store(directory: &TempDir, probe: &Probe) -> Store {
    Store::open(options(
        &DataDir::new(directory.path().join("data")),
        probe,
        "cli",
        "test-build",
    ))
    .await
    .expect("open store")
    .store
}

async fn until(what: &str, mut done: impl FnMut() -> bool) {
    tokio::time::timeout(SOON, async {
        while !done() {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .unwrap_or_else(|_| panic!("timed out waiting for {what}"));
}

const GAME: u128 = 77;

/// Starts a human game and gives it a live actor in the core's registry.
async fn live_game(
    core: &Lifecycle<TestHost>,
    directory: &TempDir,
    probe: &Probe,
) -> crate::session::SessionHandle {
    let side = plain_store(directory, probe).await;
    let ids = [1_u128, 2].map(|v| PlayerId::from_uuid(uuid::Uuid::from_u128(v)));
    for (n, id) in ids.iter().enumerate() {
        side.register_player(NewPlayer {
            id: *id,
            name: format!("human-{n}"),
            start_category: Category::Novice,
            strict_elo: Category::Novice.baseline(),
            training_elo: Category::Novice.baseline(),
            preferences_json: "{}".to_owned(),
        })
        .await
        .expect("register player");
    }
    let [white, black] = ids.map(|player| Seat {
        player,
        kind: PlayerKind::Human,
    });
    let outcome = GameSetupService::new(side, Arc::new(TestTime))
        .start(
            GameSetup {
                game_id: GameId::from_uuid(uuid::Uuid::from_u128(GAME)),
                matchup: Matchup::HumanHuman,
                mode: Mode::Strict,
                white,
                black,
                start: StartPosition::Standard,
                clock: None,
            },
            None,
        )
        .await
        .expect("start game");
    let StartOutcome::Prepared(prepared) = outcome else {
        panic!("a new game")
    };
    let _: Stamp = prepared.stamp;
    core.admit_sessions()
        .await
        .expect("running")
        .registry()
        .create_session(prepared)
        .expect("session")
}

#[tokio::test]
async fn first_launch_is_ready_with_one_roster_and_a_second_start_adds_none() {
    let (directory, probe) = (TempDir::new().unwrap(), Probe::new());
    for _ in 0..2 {
        let core = open(&directory, &probe).await;
        assert_eq!(core.phase(), Phase::Ready);
        let store = plain_store(&directory, &probe).await;
        assert_eq!(
            store.roster_indexes().await.unwrap(),
            (0..25).collect::<Vec<_>>()
        );
        drop(store);
        core.shutdown(SOON).await;
    }
}

#[tokio::test]
async fn ct_app_35_ready_only_after_the_worker_acknowledges_readiness() {
    let (directory, probe) = (TempDir::new().unwrap(), Probe::new());
    probe.ready_gate.send_replace(false);
    let opening = tokio::spawn(Lifecycle::open(host(&directory, &probe)));
    until("the worker", || {
        probe.worker_store.lock().unwrap().strong_count() > 0
    })
    .await;
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert!(!opening.is_finished(), "no core before readiness");
    probe.ready_gate.send_replace(true);
    let core = opening.await.unwrap().expect("ready");
    assert_eq!(core.phase(), Phase::Ready);
    core.shutdown(SOON).await;
}

#[tokio::test]
async fn ct_app_35_a_worker_that_cannot_become_ready_gives_no_core_and_releases_the_store() {
    let (directory, probe) = (TempDir::new().unwrap(), Probe::new());
    probe.break_readiness.store(true, Ordering::SeqCst);
    let result = Lifecycle::open(host(&directory, &probe)).await;
    assert!(matches!(result, Err(LifecycleError::Worker(_))));
    drop(result);
    assert_eq!(probe.pool_shutdowns.load(Ordering::SeqCst), 1);
    assert!(!probe.store_held(), "the Store is released");
    let store = plain_store(&directory, &probe).await;
    assert!(store.list_live_processes().await.unwrap().len() <= 1);
}

#[tokio::test]
async fn readiness_needs_no_engine() {
    let (directory, probe) = (TempDir::new().unwrap(), Probe::new());
    probe.engine_missing.store(true, Ordering::SeqCst);
    let core = open(&directory, &probe).await;
    assert_eq!(core.phase(), Phase::Ready);
    assert_eq!(probe.engine_requests.load(Ordering::SeqCst), 0);
    assert!(probe.engine.calls().is_empty());
    core.shutdown(SOON).await;
}

#[tokio::test]
async fn private_legal_moves_query_checks_admission_and_returns_uci_and_san() {
    let (directory, probe) = (TempDir::new().unwrap(), Probe::new());
    let core = Arc::new(open(&directory, &probe).await);
    let client = FrontEndSession::new(Arc::clone(&core));
    let legal_moves = || Query::LegalMoves {
        fen: chess_rules::Position::standard().to_fen().to_string(),
    };

    let Reply::LegalMoves { moves } = client.query(legal_moves()).await.unwrap();
    assert_eq!(moves.len(), 20);
    assert!(moves.iter().any(|mv| mv.uci == "e2e4" && mv.san == "e4"));
    assert_eq!(
        client
            .query(Query::LegalMoves {
                fen: "not a FEN".to_owned(),
            })
            .await,
        Err(QueryFailure::InvalidFen)
    );
    assert_eq!(probe.engine_requests.load(Ordering::SeqCst), 0);

    let admitted = core.admit(CommandClass::Ordinary).await.unwrap();
    let mut phases = core.watch_phase();
    let stopping = tokio::spawn({
        let core = Arc::clone(&core);
        async move { core.shutdown(SOON).await }
    });
    phases
        .wait_for(|phase| *phase == Phase::ShuttingDown)
        .await
        .unwrap();
    assert_eq!(
        client.query(legal_moves()).await,
        Err(QueryFailure::ShuttingDown)
    );
    drop(admitted);
    stopping.await.unwrap();
    assert_eq!(
        client.query(legal_moves()).await,
        Err(QueryFailure::CoreClosed)
    );

    std::fs::remove_file(DataDir::new(directory.path().join("data")).db_path()).unwrap();
    let recovery = Arc::new(open(&directory, &probe).await);
    let client = FrontEndSession::new(Arc::clone(&recovery));
    assert_eq!(
        client.query(legal_moves()).await,
        Err(QueryFailure::StoreMissing)
    );
    recovery.shutdown(SOON).await;
}

#[tokio::test]
async fn another_build_version_gives_no_core() {
    let (directory, probe) = (TempDir::new().unwrap(), Probe::new());
    let core = open(&directory, &probe).await;
    let mut other = host(&directory, &probe);
    other.kind = "server";
    other.build = "other-build";
    assert!(matches!(
        Lifecycle::open(other).await,
        Err(LifecycleError::Store(
            StoreError::OtherVersionRunning { .. }
        ))
    ));
    core.shutdown(SOON).await;
    drop(core);
    let cli_log = std::fs::read_to_string(directory.path().join("data/logs/chess-cli.log"))
        .expect("successful startup is recorded in its process-kind log");
    assert!(cli_log.contains("event=startup_started process=cli"));
    assert!(cli_log.contains("event=startup_ready process=cli"));
    let log = std::fs::read_to_string(directory.path().join("data/logs/chess-server.log"))
        .expect("failed startup is recorded in its process-kind log");
    assert!(log.contains("event=startup_started process=server"));
    assert!(log.contains("event=startup_failed"));
    assert!(log.contains("code=other_version_running"));
    assert!(!log.contains("other-build"));
}

#[tokio::test]
async fn a_missing_store_gives_recovery_mode_and_create_fresh_reaches_ready() {
    let (directory, probe) = (TempDir::new().unwrap(), Probe::new());
    open(&directory, &probe).await.shutdown(SOON).await;
    probe.readiness_waiters.store(0, Ordering::SeqCst);
    std::fs::remove_file(DataDir::new(directory.path().join("data")).db_path()).unwrap();
    probe.claims.store(0, Ordering::SeqCst);

    let core = open(&directory, &probe).await;
    let missing = Phase::NeedsRecovery(RecoveryProblem::StoreMissing);
    assert_eq!(core.phase(), missing);
    assert_eq!(
        core.admit(CommandClass::Ordinary).await.err(),
        Some(Refused::NeedsRecovery(RecoveryProblem::StoreMissing))
    );
    for class in [
        CommandClass::CreateFreshStore,
        CommandClass::RestoreBackup,
        CommandClass::PreviewDataImport,
        CommandClass::ApplyDataImport,
    ] {
        assert!(core.admit(class).await.is_ok(), "{class:?}");
    }
    assert_eq!(probe.claims(), 0, "no worker in recovery mode");

    // Ready waits for the worker also after recovery.
    probe.ready_gate.send_replace(false);
    let core = Arc::new(core);
    let recovering = tokio::spawn({
        let core = Arc::clone(&core);
        async move { core.create_fresh_store().await.map(drop) }
    });
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(!recovering.is_finished());
    assert_eq!(core.phase(), missing);
    probe.ready_gate.send_replace(true);
    recovering.await.unwrap().expect("fresh store");
    assert_eq!(core.phase(), Phase::Ready);
    assert!(core.admit(CommandClass::Ordinary).await.is_ok());
    assert!(matches!(
        core.create_fresh_store().await,
        Err(LifecycleError::Refused(Refused::NotInRecovery))
    ));
    core.shutdown(SOON).await;
    assert!(!probe.store_held());
}

#[tokio::test]
async fn failed_fresh_store_start_closes_core_logs_report_and_reopen_finishes_roster() {
    let (directory, probe) = (TempDir::new().unwrap(), Probe::new());
    open(&directory, &probe).await.shutdown(SOON).await;
    let data = DataDir::new(directory.path().join("data"));
    std::fs::remove_file(data.db_path()).unwrap();

    let core = open(&directory, &probe).await;
    assert_eq!(
        core.phase(),
        Phase::NeedsRecovery(RecoveryProblem::StoreMissing)
    );
    let fault = chess_store::fault::FaultPlan::new()
        .errno("roster.before_commit", 5)
        .once()
        .install(data.root())
        .unwrap();

    let error = core.create_fresh_store().await.expect_err("roster fault");
    assert!(matches!(
        map_lifecycle_error(error, CorrelationId::new(7)),
        OpenError::StoreUnavailable { .. }
    ));
    assert_eq!(fault.fired("roster.before_commit"), 1);
    assert_eq!(core.phase(), Phase::Closed);
    assert_eq!(
        core.admit(CommandClass::Ordinary).await.err(),
        Some(Refused::Closed)
    );
    for class in [
        CommandClass::CreateFreshStore,
        CommandClass::RestoreBackup,
        CommandClass::PreviewDataImport,
        CommandClass::ApplyDataImport,
    ] {
        assert_eq!(core.admit(class).await.err(), Some(Refused::Closed));
    }
    assert_eq!(core.admit_sessions().await.err(), Some(Refused::Closed));
    let log_path = data.root().join("logs/chess-cli.log");
    drop(fault);
    drop(core);

    let log = std::fs::read_to_string(log_path).expect("recovery log retained with set-aside");
    assert!(log.contains("event=recovery_succeeded operation=create_fresh_store"));
    let set_aside_count = log
        .split("set_aside_entries=")
        .nth(1)
        .and_then(|tail| tail.split_whitespace().next())
        .and_then(|value| value.parse::<u64>().ok())
        .expect("safe set-aside summary retained in diagnostic event");
    assert!(set_aside_count > 0);
    assert!(!log.contains(&directory.path().display().to_string()));

    let reopened = open(&directory, &probe).await;
    assert_eq!(reopened.phase(), Phase::Ready);
    let store = plain_store(&directory, &probe).await;
    assert_eq!(
        store.roster_indexes().await.unwrap(),
        (0..25).collect::<Vec<_>>()
    );
    drop(store);
    reopened.shutdown(SOON).await;
}

#[tokio::test]
async fn failed_restore_start_closes_core_logs_report_and_reopen_finishes_roster() {
    let directory = TempDir::new().unwrap();
    let source_data = DataDir::new(directory.path().join("empty-store"));
    let source =
        Store::open(StoreOptions::new(source_data.clone()).with_process("cli", "backup-source"))
            .await
            .expect("open empty backup source")
            .store;
    source.deregister_process().await.unwrap();
    drop(source);
    let backup = directory.path().join("empty-backup.db");
    std::fs::copy(source_data.db_path(), &backup).unwrap();

    let (probe_dir, probe) = (TempDir::new().unwrap(), Probe::new());
    open(&probe_dir, &probe).await.shutdown(SOON).await;
    let data = DataDir::new(probe_dir.path().join("data"));
    std::fs::remove_file(data.db_path()).unwrap();
    let core = open(&probe_dir, &probe).await;
    assert_eq!(
        core.phase(),
        Phase::NeedsRecovery(RecoveryProblem::StoreMissing)
    );
    let fault = chess_store::fault::FaultPlan::new()
        .errno("roster.before_commit", 5)
        .once()
        .install(data.root())
        .unwrap();

    let error = core
        .restore_backup(true, backup)
        .await
        .expect_err("roster fault after restore");
    assert!(matches!(
        map_lifecycle_error(error, CorrelationId::new(8)),
        OpenError::StoreUnavailable { .. }
    ));
    assert_eq!(fault.fired("roster.before_commit"), 1);
    assert_eq!(core.phase(), Phase::Closed);
    assert_eq!(
        core.admit(CommandClass::Ordinary).await.err(),
        Some(Refused::Closed)
    );
    for class in [
        CommandClass::CreateFreshStore,
        CommandClass::RestoreBackup,
        CommandClass::PreviewDataImport,
        CommandClass::ApplyDataImport,
    ] {
        assert_eq!(core.admit(class).await.err(), Some(Refused::Closed));
    }
    assert_eq!(core.admit_sessions().await.err(), Some(Refused::Closed));
    let log_path = data.root().join("logs/chess-cli.log");
    drop(fault);
    drop(core);

    let log = std::fs::read_to_string(log_path).expect("recovery success log");
    assert!(log.contains("event=recovery_succeeded operation=restore_backup"));
    for summary_field in [
        "set_aside_entries=",
        "games_created=",
        "games_replayed=",
        "games_finalised=",
        "games_skipped=",
        "moves_recovered=",
        "unrestored_journals=",
    ] {
        assert!(log.contains(summary_field));
    }
    assert!(!log.contains(&probe_dir.path().display().to_string()));

    let reopened = open(&probe_dir, &probe).await;
    assert_eq!(reopened.phase(), Phase::Ready);
    let store = plain_store(&probe_dir, &probe).await;
    assert_eq!(
        store.roster_indexes().await.unwrap(),
        (0..25).collect::<Vec<_>>()
    );
    drop(store);
    reopened.shutdown(SOON).await;
}

#[tokio::test]
async fn admission_rechecks_phase_after_waiting_for_the_read_lock() {
    let (directory, probe) = (TempDir::new().unwrap(), Probe::new());
    let core = open(&directory, &probe).await;
    let write = Arc::clone(&core.admission).write_owned().await;
    let mut admission = Box::pin(core.admit(CommandClass::Ordinary));
    assert!(
        tokio::time::timeout(Duration::from_millis(30), &mut admission)
            .await
            .is_err()
    );

    core.phase.send_replace(Phase::ShuttingDown);
    drop(write);
    assert!(matches!(admission.await, Err(Refused::Closing)));
    core.phase.send_replace(Phase::Closed);
}

#[tokio::test]
async fn recovery_completion_does_not_publish_ready_after_shutdown_begins() {
    let (directory, probe) = (TempDir::new().unwrap(), Probe::new());
    open(&directory, &probe).await.shutdown(SOON).await;
    probe.readiness_waiters.store(0, Ordering::SeqCst);
    std::fs::remove_file(DataDir::new(directory.path().join("data")).db_path()).unwrap();
    let core = Arc::new(open(&directory, &probe).await);
    probe.ready_gate.send_replace(false);
    let recovery = tokio::spawn({
        let core = Arc::clone(&core);
        async move { core.create_fresh_store().await.map(drop) }
    });
    until("recovery waiting for worker readiness", || {
        probe.readiness_waiters.load(Ordering::SeqCst) > 0
    })
    .await;

    let keeper = core.admit(CommandClass::CreateFreshStore).await.unwrap();
    let mut phases = core.watch_phase();
    let shutdown = tokio::spawn({
        let core = Arc::clone(&core);
        async move { core.shutdown(SOON).await }
    });
    phases
        .wait_for(|phase| *phase == Phase::ShuttingDown)
        .await
        .unwrap();
    probe.ready_gate.send_replace(true);
    recovery.await.unwrap().expect("recovery completes");
    assert_eq!(core.phase(), Phase::ShuttingDown);
    drop(keeper);
    shutdown.await.unwrap();
    assert_eq!(core.phase(), Phase::Closed);
}

#[tokio::test]
async fn dropping_recovery_caller_does_not_cancel_recovery_work() {
    let (directory, probe) = (TempDir::new().unwrap(), Probe::new());
    open(&directory, &probe).await.shutdown(SOON).await;
    probe.readiness_waiters.store(0, Ordering::SeqCst);
    std::fs::remove_file(DataDir::new(directory.path().join("data")).db_path()).unwrap();
    let core = Arc::new(open(&directory, &probe).await);
    probe.ready_gate.send_replace(false);
    let recovery = tokio::spawn({
        let core = Arc::clone(&core);
        async move { core.create_fresh_store().await.map(drop) }
    });
    until("recovery waiting for worker readiness", || {
        probe.readiness_waiters.load(Ordering::SeqCst) > 0
    })
    .await;
    recovery.abort();
    assert!(
        recovery
            .await
            .expect_err("caller task was aborted")
            .is_cancelled()
    );
    probe.ready_gate.send_replace(true);
    let mut phases = core.watch_phase();
    tokio::time::timeout(SOON, phases.wait_for(|phase| *phase == Phase::Ready))
        .await
        .unwrap_or_else(|_| panic!("recovery task did not reach Ready: {:?}", core.phase()))
        .expect("phase receiver remains open");
    core.shutdown(SOON).await;
}

#[tokio::test]
async fn a_corrupt_store_stays_in_recovery_until_a_restore_succeeds() {
    let (directory, probe) = (TempDir::new().unwrap(), Probe::new());
    // The second start takes the automatic backup.
    for _ in 0..2 {
        open(&directory, &probe).await.shutdown(SOON).await;
    }
    let data = DataDir::new(directory.path().join("data"));
    let taken = std::fs::read_dir(data.root().join("backups"))
        .expect("a backup directory")
        .map(|entry| entry.unwrap().path())
        .find(|path| path.extension().is_some_and(|e| e == "db"))
        .expect("an automatic backup");
    let backup = directory.path().join("backup.db");
    std::fs::copy(taken, &backup).unwrap();
    std::fs::write(
        data.db_path(),
        b"not a database, and long enough to be read",
    )
    .unwrap();
    for suffix in ["-wal", "-shm"] {
        let mut side = data.db_path().into_os_string();
        side.push(suffix);
        let _ = std::fs::remove_file(side);
    }

    let core = open(&directory, &probe).await;
    let corrupt = Phase::NeedsRecovery(RecoveryProblem::StoreCorrupt);
    assert_eq!(core.phase(), corrupt);
    assert!(matches!(
        core.restore_backup(false, backup.clone()).await,
        Err(LifecycleError::Confirmation(_))
    ));
    assert!(
        core.restore_backup(true, directory.path().join("absent.db"))
            .await
            .is_err()
    );
    assert_eq!(core.phase(), corrupt);
    core.restore_backup(true, backup).await.expect("restore");
    assert_eq!(core.phase(), Phase::Ready);
    assert!(probe.store_held(), "the reopened Store uses the Host clock");
    core.shutdown(SOON).await;
    assert!(!probe.store_held());
}

#[tokio::test]
async fn clr_02_registry_access_drains_before_shutdown_releases_the_store() {
    let (directory, probe) = (TempDir::new().unwrap(), Probe::new());
    let core = Arc::new(open(&directory, &probe).await);
    let admitted = core.admit_sessions().await.expect("running");
    let mut phases = core.watch_phase();
    let stopping = tokio::spawn({
        let core = Arc::clone(&core);
        async move { core.shutdown(SOON).await }
    });
    phases
        .wait_for(|phase| *phase == Phase::ShuttingDown)
        .await
        .unwrap();

    assert!(matches!(core.admit_sessions().await, Err(Refused::Closing)));
    assert!(!stopping.is_finished());
    assert!(probe.store_held());
    drop(admitted);

    stopping.await.unwrap();
    assert_eq!(core.phase(), Phase::Closed);
    assert!(!probe.store_held());
}

#[tokio::test]
async fn ut_app_42_shutdown_closes_admission_drains_it_and_releases_in_order() {
    let (directory, probe) = (TempDir::new().unwrap(), Probe::new());
    let core = Arc::new(open(&directory, &probe).await);
    until("the first claim", || probe.claims() > 0).await;
    let admitted = core.admit(CommandClass::Ordinary).await.unwrap();
    let mut phases = core.watch_phase();
    let stopping = tokio::spawn({
        let core = Arc::clone(&core);
        async move { core.shutdown(SOON).await }
    });
    phases
        .wait_for(|phase| *phase == Phase::ShuttingDown)
        .await
        .unwrap();
    assert_eq!(
        core.admit(CommandClass::Ordinary).await.err(),
        Some(Refused::Closing)
    );
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert!(!stopping.is_finished(), "an admitted command is waited for");
    assert_eq!(probe.pool_shutdowns.load(Ordering::SeqCst), 0);
    drop(admitted);

    let report = stopping.await.unwrap();
    assert!(!report.suspend_failed);
    assert!(!report.task_failed);
    assert!(!report.worker.expect("a worker ran").ended_unexpectedly);
    assert_eq!(core.phase(), Phase::Closed);
    // At pool shutdown the worker had let go of its Store, and the Store was not yet closed.
    assert_eq!(*probe.at_pool_shutdown.lock().unwrap(), Some((0, true)));
    assert!(!probe.store_held(), "the Store is closed on return");
    let claims = probe.claims();
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert_eq!(probe.claims(), claims);
    assert_eq!(core.shutdown(SOON).await, report);
    assert_eq!(probe.pool_shutdowns.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn fnd_clr_05_pool_shutdown_panic_is_reported_to_every_caller() {
    let (directory, probe) = (TempDir::new().unwrap(), Probe::new());
    probe.break_pool_shutdown.store(true, Ordering::SeqCst);
    let core = open(&directory, &probe).await;

    let (first, concurrent) = tokio::join!(core.shutdown(SOON), core.shutdown(SOON));
    assert_eq!(core.phase(), Phase::Closed);
    assert!(first.task_failed);
    assert!(!first.suspend_failed);
    assert!(!first.worker.unwrap().ended_unexpectedly);
    assert_eq!(first, concurrent);
    assert_eq!(first, core.shutdown(Duration::ZERO).await);
    assert_eq!(probe.pool_shutdowns.load(Ordering::SeqCst), 1);
    assert_eq!(*probe.at_pool_shutdown.lock().unwrap(), Some((0, true)));
    assert!(!probe.store_held());
}

#[tokio::test]
async fn fnd_clr_05_cancelled_heartbeat_join_is_reported() {
    let (directory, probe) = (TempDir::new().unwrap(), Probe::new());
    let core = open(&directory, &probe).await;
    {
        let parts = core.inner.parts.lock().await;
        let Parts::Running(running) = &*parts else {
            panic!("core is running");
        };
        running.heartbeat.task.abort();
    }

    let report = core.shutdown(SOON).await;
    assert!(report.task_failed);
    assert_eq!(core.phase(), Phase::Closed);
    assert_eq!(core.shutdown(SOON).await, report);
    assert!(!probe.store_held());
}

#[tokio::test]
async fn shutdown_suspends_a_live_session_durably() {
    let (directory, probe) = (TempDir::new().unwrap(), Probe::new());
    let core = open(&directory, &probe).await;
    let handle = live_game(&core, &directory, &probe).await;
    let report = core.shutdown(SOON).await;
    assert!(!report.suspend_failed);
    assert!(handle.snapshot().await.is_err(), "the actor has ended");
    assert!(!probe.store_held());

    let store = plain_store(&directory, &probe).await;
    let plan = crate::resume::resume_game(&store, handle.game_id(), &TestTime)
        .await
        .expect("resumable");
    let crate::resume::ResumePlan::Active(resumed) = plan else {
        panic!("still in progress")
    };
    let records = format!("{:?}", resumed.recovered.records);
    assert!(records.contains("Shutdown"), "{records}");
}

#[tokio::test]
async fn shutdown_reports_a_failed_suspension_and_releases_the_store() {
    let (directory, probe) = (TempDir::new().unwrap(), Probe::new());
    let core = open(&directory, &probe).await;
    let handle = live_game(&core, &directory, &probe).await;
    probe.break_session_time.store(true, Ordering::SeqCst);

    let report = core.shutdown(SOON).await;
    assert!(report.suspend_failed);
    assert!(!report.task_failed);
    assert_eq!(core.phase(), Phase::Closed);
    assert_eq!(core.shutdown(SOON).await, report);
    assert!(handle.snapshot().await.is_err());
    assert!(!probe.store_held());

    let store = plain_store(&directory, &probe).await;
    let plan = crate::resume::resume_game(&store, handle.game_id(), &TestTime)
        .await
        .expect("resumable after the failed suspension");
    let crate::resume::ResumePlan::Active(resumed) = plan else {
        panic!("still in progress")
    };
    assert!(!format!("{:?}", resumed.recovered.records).contains("Shutdown"));
}

#[tokio::test]
async fn fnd_clr_01_shutdown_after_a_finished_game_reports_no_suspension_failure() {
    let (directory, probe) = (TempDir::new().unwrap(), Probe::new());
    let core = open(&directory, &probe).await;
    let handle = live_game(&core, &directory, &probe).await;
    handle.resign(Side::White, true).await.expect("resign");
    assert!(!core.shutdown(SOON).await.suspend_failed);
    assert!(!probe.store_held());
}

#[tokio::test]
async fn fnd_clr_03_the_worker_stops_claiming_while_admitted_commands_drain() {
    let (directory, probe) = (TempDir::new().unwrap(), Probe::new());
    let core = Arc::new(open(&directory, &probe).await);
    until("the first claim", || probe.claims() > 0).await;
    tokio::time::sleep(Duration::from_millis(100)).await;
    let admitted = core.admit(CommandClass::Ordinary).await.unwrap();
    let mut phases = core.watch_phase();
    let stopping = tokio::spawn({
        let core = Arc::clone(&core);
        async move { core.shutdown(SOON).await }
    });
    phases
        .wait_for(|phase| *phase == Phase::ShuttingDown)
        .await
        .unwrap();
    tokio::time::sleep(Duration::from_millis(50)).await;
    let claims = probe.claims();
    core.job_queued(&admitted).await;
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(probe.claims(), claims, "no claim after admission closed");
    drop(admitted);
    assert!(!stopping.await.unwrap().worker.unwrap().ended_unexpectedly);
}

#[tokio::test]
async fn ct_app_36_a_finished_game_wakes_the_worker_and_shutdown_leaves_no_partial_ply() {
    let (directory, probe) = (TempDir::new().unwrap(), Probe::new());
    probe.engine.set_default(FakeBehavior::Hang);
    let core = open(&directory, &probe).await;
    let handle = live_game(&core, &directory, &probe).await;
    until("an idle worker", || probe.claims() > 0).await;
    handle
        .make_move(Move::from_uci("e2e4").expect("legal move"), 0)
        .await
        .expect("move");
    handle.resign(Side::White, true).await.expect("resign");
    // Well inside the 5 s idle tick: the wake signal reached the worker.
    until("the search", || probe.engine.search_count() > 0).await;
    let claims = probe.claims();

    let report = core.shutdown(SOON).await;
    assert!(!report.worker.unwrap().deadline_exceeded);
    assert_eq!(probe.claims(), claims, "no new claim");
    assert!(!probe.store_held());

    let store = plain_store(&directory, &probe).await;
    let analysis = store.get_game_analysis(handle.game_id()).await.unwrap();
    assert!(analysis.evals.is_empty(), "no partial evaluation");
    assert_eq!(store.claim_job("later".to_owned()).await.unwrap(), None);
    probe.wall.fetch_add(11_000, Ordering::SeqCst);
    assert_eq!(
        store.claim_job("later".to_owned()).await.unwrap(),
        Some(handle.game_id()),
        "a later owner reclaims the stale job"
    );
}

#[tokio::test]
async fn fnd_aw_04_the_join_is_awaited_past_the_deadline_and_survives_a_dropped_caller() {
    let (directory, probe) = (TempDir::new().unwrap(), Probe::new());
    probe.claim_gate.send_replace(false);
    let core = Arc::new(open(&directory, &probe).await);
    until("a held claim", || probe.claims() > 0).await;

    // The caller gives up; the shutdown goes on and keeps the Store open under the worker.
    assert!(
        tokio::time::timeout(Duration::from_millis(100), core.shutdown(Duration::ZERO))
            .await
            .is_err()
    );
    assert_eq!(core.phase(), Phase::ShuttingDown);
    assert!(probe.store_held());
    assert_eq!(probe.pool_shutdowns.load(Ordering::SeqCst), 0);

    probe.claim_gate.send_replace(true);
    core.shutdown(Duration::ZERO).await;
    assert_eq!(core.phase(), Phase::Closed);
    assert_eq!(probe.pool_shutdowns.load(Ordering::SeqCst), 1);
    assert!(!probe.store_held());
}

#[tokio::test]
async fn fnd_aw_04_a_late_join_is_reported() {
    let (directory, probe) = (TempDir::new().unwrap(), Probe::new());
    probe.claim_gate.send_replace(false);
    let core = Arc::new(open(&directory, &probe).await);
    until("a held claim", || probe.claims() > 0).await;
    let stopping = tokio::spawn({
        let core = Arc::clone(&core);
        async move { core.shutdown(Duration::ZERO).await }
    });
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert!(!stopping.is_finished());
    probe.claim_gate.send_replace(true);
    assert!(stopping.await.unwrap().worker.unwrap().deadline_exceeded);
}

#[tokio::test]
async fn a_queued_job_outside_a_session_wakes_the_idle_worker() {
    let (directory, probe) = (TempDir::new().unwrap(), Probe::new());
    let core = open(&directory, &probe).await;
    until("the first claim", || probe.claims() > 0).await;
    tokio::time::sleep(Duration::from_millis(100)).await;
    let claims = probe.claims();
    let admitted = core.admit(CommandClass::Ordinary).await.unwrap();
    core.job_queued(&admitted).await;
    until("a claim before the idle tick", || probe.claims() > claims).await;
    drop(admitted);
    core.shutdown(SOON).await;
}
