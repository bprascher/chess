//! DD-APP-13 at the worker handle: UT-APP-07 (worker part), 41 to 50 (handle halves of 41 to
//! 43), CT-APP-12 (worker parts) and CT-APP-38. Temp-directory Stores; the Store's wall clock
//! (job leases) and the worker's own timers are both injected. The `Core` halves are not here.

use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicI64, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread::ThreadId;
use std::time::Duration;

use chess_domain::{
    Category, GameContext, GameId, GameResult, GameStatus, Matchup, Mode, MonoMs, PlayerId,
    TimeSource, WallMs,
};
use chess_engine::{
    AnalysisPriority, BinarySource, Engine, EngineConfig, EngineError, EnginePersonality,
    EnginePool, Health, LocatedBinary, ProcessSpawner, PvLine, Score, SearchLimits, SearchPosition,
    SearchRequest, SearchResult, UciMove,
};
use chess_rules::{Fen, Move, Position, Side};
use chess_store::{
    DataDir, EvalFlag, GameAnalysis, GameImport, GameRecord, ImportPlan, JobState, Merge,
    MoveEvalRow, MoveRow, NewPlayer, Store, StoreError, StoreOptions,
};
use tempfile::TempDir;
use tokio::sync::watch;

use super::*;
use crate::gateway::{AuditDecision, EngineFactory, EngineGateway, EnginePurpose};
use crate::session::SessionRegistry;

// ---- clocks ----------------------------------------------------------------------------

struct TestTime;

impl TimeSource for TestTime {
    fn mono(&self) -> MonoMs {
        MonoMs(1)
    }

    fn wall(&self) -> WallMs {
        WallMs(1)
    }
}

/// The worker's clock: it moves only when a test moves it.
struct ManualClock {
    time: watch::Sender<Duration>,
    sleepers: Mutex<Vec<(u64, Duration)>>,
    next: AtomicU64,
}

struct Sleeper<'a> {
    clock: &'a ManualClock,
    id: u64,
}

impl Drop for Sleeper<'_> {
    fn drop(&mut self) {
        self.clock
            .sleepers
            .lock()
            .unwrap()
            .retain(|(id, _)| *id != self.id);
    }
}

impl ManualClock {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            time: watch::channel(Duration::ZERO).0,
            sleepers: Mutex::new(Vec::new()),
            next: AtomicU64::new(0),
        })
    }

    fn set(&self, time: Duration) {
        self.time.send_replace(time);
    }

    /// The next deadline somebody waits for, once every woken sleeper has gone.
    fn next_deadline(&self) -> Option<Duration> {
        let now = self.now();
        let sleepers = self.sleepers.lock().unwrap();
        if sleepers.iter().any(|(_, at)| *at <= now) {
            return None;
        }
        sleepers.iter().map(|(_, at)| *at).min()
    }

    /// Waits until the worker waits on this clock, then moves time to what it waits for.
    async fn step(&self) -> Duration {
        until("a timer", || self.next_deadline().is_some()).await;
        let at = self.next_deadline().expect("a timer");
        self.set(at);
        at
    }
}

impl WorkerClock for ManualClock {
    fn now(&self) -> Duration {
        *self.time.borrow()
    }

    async fn sleep_until(&self, at: Duration) {
        if self.now() >= at {
            return;
        }
        let id = self.next.fetch_add(1, Ordering::Relaxed);
        self.sleepers.lock().unwrap().push((id, at));
        let _sleeper = Sleeper { clock: self, id };
        let mut time = self.time.subscribe();
        let _ = time.wait_for(|now| *now >= at).await;
    }
}

async fn until(what: &str, mut done: impl FnMut() -> bool) {
    let deadline = std::time::Instant::now() + Duration::from_secs(60);
    while !done() {
        assert!(
            std::time::Instant::now() < deadline,
            "timed out waiting for {what}"
        );
        tokio::time::sleep(Duration::from_millis(2)).await;
    }
}

/// Real time for the worker to do something it must not do.
async fn settle() {
    tokio::time::sleep(Duration::from_millis(150)).await;
}

fn secs(s: u64) -> Duration {
    Duration::from_secs(s)
}

// ---- the Store seam --------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Op {
    Requeue,
    Enqueue,
    Claim,
    Beat,
    Complete,
    Fail,
    Upsert,
    Read,
}

#[derive(Debug, Clone, Copy)]
enum Inject {
    Pass,
    Busy,
    /// A failure that is not retried.
    Refuse,
    Panic,
}

#[derive(Debug, Clone)]
struct Call {
    op: Op,
    at: Duration,
    owner: Option<String>,
}

/// The real temp-directory Store, with the calls recorded and failures or delays on demand.
struct ProbeStore {
    store: Store,
    clock: Arc<ManualClock>,
    calls: Mutex<Vec<Call>>,
    once: Mutex<HashMap<Op, VecDeque<Inject>>>,
    always: Mutex<HashMap<Op, Inject>>,
    gates: Mutex<HashMap<Op, watch::Receiver<bool>>>,
    writes: AtomicUsize,
    most_writes: AtomicUsize,
    reads: AtomicUsize,
}

struct InFlight<'a>(&'a AtomicUsize);

impl Drop for InFlight<'_> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

impl ProbeStore {
    fn new(store: &Store, clock: &Arc<ManualClock>) -> Arc<Self> {
        Arc::new(Self {
            store: store.clone(),
            clock: Arc::clone(clock),
            calls: Mutex::default(),
            once: Mutex::default(),
            always: Mutex::default(),
            gates: Mutex::default(),
            writes: AtomicUsize::new(0),
            most_writes: AtomicUsize::new(0),
            reads: AtomicUsize::new(0),
        })
    }

    fn once(&self, op: Op, inject: &[Inject]) {
        self.once
            .lock()
            .unwrap()
            .entry(op)
            .or_default()
            .extend(inject);
    }

    fn always(&self, op: Op, inject: Inject) {
        self.always.lock().unwrap().insert(op, inject);
    }

    fn clear(&self, op: Op) {
        self.always.lock().unwrap().remove(&op);
    }

    /// Calls of `op` wait until the returned sender gets `true`.
    fn gate(&self, op: Op) -> watch::Sender<bool> {
        let (open, gate) = watch::channel(false);
        self.gates.lock().unwrap().insert(op, gate);
        open
    }

    fn calls(&self) -> Vec<Call> {
        self.calls.lock().unwrap().clone()
    }

    fn count(&self, op: Op) -> usize {
        self.calls().iter().filter(|c| c.op == op).count()
    }

    fn times(&self, op: Op) -> Vec<Duration> {
        self.calls()
            .iter()
            .filter(|c| c.op == op)
            .map(|c| c.at)
            .collect()
    }

    fn writes_after(&self, index: usize) -> Vec<Op> {
        self.calls()
            .iter()
            .skip(index)
            .map(|c| c.op)
            .filter(|op| *op != Op::Read)
            .collect()
    }

    async fn enter(&self, op: Op, owner: Option<&str>) -> Result<InFlight<'_>, StoreError> {
        let counter = if op == Op::Read {
            &self.reads
        } else {
            &self.writes
        };
        let now = counter.fetch_add(1, Ordering::SeqCst) + 1;
        if op != Op::Read {
            self.most_writes.fetch_max(now, Ordering::SeqCst);
        }
        let in_flight = InFlight(counter);
        self.calls.lock().unwrap().push(Call {
            op,
            at: self.clock.now(),
            owner: owner.map(str::to_owned),
        });
        let gate = self.gates.lock().unwrap().get(&op).cloned();
        if let Some(mut gate) = gate {
            let _ = gate.wait_for(|open| *open).await;
        }
        let queued = self
            .once
            .lock()
            .unwrap()
            .get_mut(&op)
            .and_then(VecDeque::pop_front);
        match queued.or_else(|| self.always.lock().unwrap().get(&op).copied()) {
            None | Some(Inject::Pass) => Ok(in_flight),
            Some(Inject::Busy) => Err(StoreError::Busy),
            Some(Inject::Refuse) => Err(StoreError::InvariantViolated),
            Some(Inject::Panic) => panic!("injected failure in {op:?}"),
        }
    }
}

impl WorkerStore for ProbeStore {
    async fn enqueue_failed_once_per_start(&self) -> Result<u32, StoreError> {
        let _w = self.enter(Op::Requeue, None).await?;
        self.store.enqueue_failed_once_per_start().await
    }

    async fn enqueue_unevaluated_games(&self) -> Result<u32, StoreError> {
        let _w = self.enter(Op::Enqueue, None).await?;
        self.store.enqueue_unevaluated_games().await
    }

    async fn claim_job(&self, owner: String) -> Result<Option<GameId>, StoreError> {
        let _w = self.enter(Op::Claim, Some(&owner)).await?;
        self.store.claim_job(owner).await
    }

    async fn job_heartbeat(&self, game: GameId, owner: String) -> Result<(), StoreError> {
        let _w = self.enter(Op::Beat, Some(&owner)).await?;
        self.store.job_heartbeat(game, owner).await
    }

    async fn complete_job(&self, game: GameId, owner: String) -> Result<(), StoreError> {
        let _w = self.enter(Op::Complete, Some(&owner)).await?;
        self.store.complete_job(game, owner).await
    }

    async fn fail_job(&self, game: GameId, owner: String) -> Result<(), StoreError> {
        let _w = self.enter(Op::Fail, Some(&owner)).await?;
        self.store.fail_job(game, owner).await
    }

    async fn upsert_move_eval(&self, eval: MoveEvalRow) -> Result<(), StoreError> {
        let _w = self.enter(Op::Upsert, None).await?;
        self.store.upsert_move_eval(eval).await
    }

    async fn get_game(&self, game: GameId) -> Result<GameRecord, StoreError> {
        let _r = self.enter(Op::Read, None).await?;
        self.store.get_game(game).await
    }

    async fn game_moves(&self, game: GameId) -> Result<Vec<MoveRow>, StoreError> {
        let _r = self.enter(Op::Read, None).await?;
        self.store.game_moves(game).await
    }

    async fn get_game_analysis(&self, game: GameId) -> Result<GameAnalysis, StoreError> {
        let _r = self.enter(Op::Read, None).await?;
        self.store.get_game_analysis(game).await
    }
}

// ---- the engine ------------------------------------------------------------------------

#[derive(Debug, Clone)]
enum Reply {
    Answer,
    NoInfo,
    Fail(EngineError),
    /// Answers only after `release`.
    Hang,
}

struct EngineState {
    /// Number of moves in each searched position.
    searched: Mutex<Vec<usize>>,
    priorities: Mutex<Vec<AnalysisPriority>>,
    replies: Mutex<VecDeque<Reply>>,
    /// Side-to-move score by number of moves; `Cp(10)` otherwise.
    scores: Mutex<HashMap<usize, Score>>,
    version: Mutex<Result<String, EngineError>>,
    available: Mutex<bool>,
    dropped: AtomicUsize,
    release: watch::Sender<bool>,
}

#[derive(Clone)]
struct TestEngine(Arc<EngineState>);

struct Dropped<'a> {
    state: &'a EngineState,
    answered: bool,
}

impl Drop for Dropped<'_> {
    fn drop(&mut self) {
        if !self.answered {
            self.state.dropped.fetch_add(1, Ordering::SeqCst);
        }
    }
}

impl TestEngine {
    fn new() -> Self {
        Self(Arc::new(EngineState {
            searched: Mutex::default(),
            priorities: Mutex::default(),
            replies: Mutex::default(),
            scores: Mutex::default(),
            version: Mutex::new(Ok("TestEngine 1".to_owned())),
            available: Mutex::new(true),
            dropped: AtomicUsize::new(0),
            release: watch::channel(false).0,
        }))
    }

    fn push(&self, reply: Reply) {
        self.0.replies.lock().unwrap().push_back(reply);
    }

    fn score(&self, plies: usize, score: Score) {
        self.0.scores.lock().unwrap().insert(plies, score);
    }

    fn searched(&self) -> Vec<usize> {
        self.0.searched.lock().unwrap().clone()
    }

    fn dropped(&self) -> usize {
        self.0.dropped.load(Ordering::SeqCst)
    }

    fn release(&self) {
        self.0.release.send_replace(true);
    }
}

fn position_of(position: &SearchPosition) -> (Position, usize) {
    match position {
        SearchPosition::Fen(fen) => (Position::from_fen(fen), 0),
        SearchPosition::Moves { start, moves } => {
            let mut p = start
                .as_ref()
                .map_or_else(Position::standard, Position::from_fen);
            for m in moves {
                p = p.play(Move::from_uci(m.as_str()).unwrap()).unwrap();
            }
            (p, moves.len())
        }
    }
}

impl Engine for TestEngine {
    async fn search(&self, req: SearchRequest) -> Result<SearchResult, EngineError> {
        assert_eq!(req.limits.movetime, SEARCH_TIME);
        assert_eq!(req.multipv, 1);
        let (position, plies) = position_of(&req.position);
        let mut legal: Vec<String> = position.legal_moves().iter().map(Move::to_uci).collect();
        legal.sort();
        assert!(
            !legal.is_empty(),
            "a position without a legal move was searched"
        );
        self.0.searched.lock().unwrap().push(plies);
        let reply = self
            .0
            .replies
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or(Reply::Answer);
        let depth = match reply {
            Reply::Answer => 7,
            Reply::NoInfo => 0,
            Reply::Fail(error) => return Err(error),
            Reply::Hang => {
                let mut dropped = Dropped {
                    state: &self.0,
                    answered: false,
                };
                let mut release = self.0.release.subscribe();
                let _ = release.wait_for(|r| *r).await;
                dropped.answered = true;
                7
            }
        };
        let best = UciMove::parse(&legal[0]).unwrap();
        let score = self
            .0
            .scores
            .lock()
            .unwrap()
            .get(&plies)
            .copied()
            .unwrap_or(Score::Cp(10));
        Ok(SearchResult {
            best: best.clone(),
            pv: vec![best.clone()],
            score,
            depth,
            lines: vec![PvLine {
                multipv: 1,
                score,
                depth,
                pv: vec![best],
            }],
            stopped_early: false,
            elapsed: Duration::ZERO,
        })
    }

    fn stop(&self) {}

    fn health(&self) -> Health {
        Health::Ready
    }
}

impl EngineFactory for TestEngine {
    type Handle = TestEngine;

    fn computer_side(
        &self,
        _game_id: GameId,
        _side: Side,
        _personality: EnginePersonality,
    ) -> Result<Self::Handle, EngineError> {
        panic!("the worker never uses a computer side")
    }

    fn analysis(&self, priority: AnalysisPriority) -> Result<Self::Handle, EngineError> {
        self.0.priorities.lock().unwrap().push(priority);
        if *self.0.available.lock().unwrap() {
            Ok(self.clone())
        } else {
            Err(EngineError::BinaryMissing)
        }
    }

    async fn version(&self, _handle: &Self::Handle) -> Result<String, EngineError> {
        self.0.version.lock().unwrap().clone()
    }
}

// ---- gateway ---------------------------------------------------------------------------

/// The real registry, with temporarily unavailable context on demand.
struct Context {
    registry: Arc<SessionRegistry>,
    transient: AtomicUsize,
    reading: AtomicUsize,
    gate: Mutex<Option<watch::Receiver<bool>>>,
}

impl GameContextProvider for Context {
    async fn context(&self, game_id: GameId) -> Result<GameContext, ContextError> {
        if self
            .transient
            .try_update(Ordering::SeqCst, Ordering::SeqCst, |n| n.checked_sub(1))
            .is_ok()
        {
            return Err(ContextError::Transient);
        }
        self.reading.fetch_add(1, Ordering::SeqCst);
        let _in_flight = InFlight(&self.reading);
        let gate = self.gate.lock().unwrap().clone();
        if let Some(mut gate) = gate {
            let _ = gate.wait_for(|open| *open).await;
        }
        self.registry.context(game_id).await
    }
}

impl LiveGameProvider for Context {
    fn live_game(&self, game_id: GameId) -> Option<chess_domain::Game> {
        self.registry.live_game(game_id)
    }
}

type Gateway<F> = EngineGateway<F, Arc<Context>, Arc<SessionRegistry>>;

fn gateway<F: EngineFactory>(store: &Store, engines: F) -> (Arc<Gateway<F>>, Arc<Context>) {
    let registry = Arc::new(SessionRegistry::new(store.clone(), Arc::new(TestTime)));
    let context = Arc::new(Context {
        registry: Arc::clone(&registry),
        transient: AtomicUsize::new(0),
        reading: AtomicUsize::new(0),
        gate: Mutex::default(),
    });
    (
        Arc::new(EngineGateway::new(engines, Arc::clone(&context), registry)),
        context,
    )
}

// ---- store fixtures --------------------------------------------------------------------

struct Fixture {
    directory: TempDir,
    wall: Arc<AtomicI64>,
    store: Store,
}

const WALL_START: i64 = 1_700_000_000_000;

async fn fixture() -> Fixture {
    let directory = TempDir::new().expect("temporary data directory");
    let wall = Arc::new(AtomicI64::new(WALL_START));
    let clock = Arc::clone(&wall);
    let options = StoreOptions::new(DataDir::new(directory.path()))
        .with_clock(Arc::new(move || clock.load(Ordering::SeqCst)));
    let store = Store::open(options).await.expect("open test store").store;
    for (id, name) in [(1_u128, "white"), (2, "black")] {
        store
            .register_player(NewPlayer {
                id: PlayerId::from_uuid(uuid::Uuid::from_u128(id)),
                name: name.to_owned(),
                start_category: Category::Novice,
                strict_elo: Category::Novice.baseline(),
                training_elo: Category::Novice.baseline(),
                preferences_json: "{}".to_owned(),
            })
            .await
            .expect("register test player");
    }
    Fixture {
        directory,
        wall,
        store,
    }
}

impl Fixture {
    /// Lets every claim lease taken so far become stale.
    fn expire_leases(&self) {
        self.wall.fetch_add(10_001, Ordering::SeqCst);
    }

    async fn add(&self, id: u128, status: GameStatus, start: Option<&str>, line: &str) -> GameId {
        let game = GameId::from_uuid(uuid::Uuid::from_u128(id));
        let mut position = start.map_or_else(Position::standard, |f| {
            Position::from_fen(&Fen::parse(f).unwrap())
        });
        let mut moves = Vec::new();
        for (ply, uci) in (1_u32..).zip(line.split_whitespace()) {
            let mv = Move::from_uci(uci).unwrap();
            let san = position.san(mv).unwrap().to_string();
            position = position.play(mv).unwrap();
            moves.push(MoveRow {
                ply,
                san,
                uci: uci.to_owned(),
                fen_after: position.to_fen().to_string(),
                think_ms: None,
                clocks_ms: None,
                played_at: None,
            });
        }
        let imported = status == GameStatus::Imported;
        let player = |n: u128| (!imported).then(|| PlayerId::from_uuid(uuid::Uuid::from_u128(n)));
        let record = GameRecord {
            id: game,
            white: player(1),
            black: player(2),
            matchup: (!imported).then_some(Matchup::HumanHuman),
            mode: (!imported).then_some(Mode::Strict),
            rated: false,
            self_play: false,
            custom_start: start.is_some(),
            start_fen: start.map(str::to_owned),
            clock: None,
            white_clock_ms: None,
            black_clock_ms: None,
            status,
            result: (status == GameStatus::Completed).then_some(GameResult::Draw),
            termination: (status == GameStatus::Completed).then(|| "agreement".to_owned()),
            voided_by: None,
            eco: None,
            opening_name: None,
            started_at: Some(WallMs(1)),
            ended_at: (status != GameStatus::InProgress).then_some(WallMs(2)),
            white_time_used_ms: None,
            black_time_used_ms: None,
            total_active_ms: None,
            analysis_used: false,
            white_elo_before: None,
            white_elo_after: None,
            black_elo_before: None,
            black_elo_after: None,
            content_hash: (status != GameStatus::InProgress)
                .then(|| format!("sha256:v1:test-{id}")),
            journal_seq: 0,
        };
        self.store
            .apply_import(ImportPlan {
                players: Vec::new(),
                games: vec![GameImport {
                    game: record,
                    moves,
                    evals: Vec::new(),
                    tags: Vec::new(),
                    variations: Vec::new(),
                    merge: Merge::Insert,
                }],
            })
            .await
            .expect("import fixture game");
        game
    }

    async fn completed(&self, id: u128, line: &str) -> GameId {
        self.add(id, GameStatus::Completed, None, line).await
    }

    async fn analysis(&self, game: GameId) -> GameAnalysis {
        self.store.get_game_analysis(game).await.expect("analysis")
    }

    async fn until_job(&self, game: GameId, state: JobState) -> GameAnalysis {
        let deadline = std::time::Instant::now() + Duration::from_secs(60);
        loop {
            let analysis = self.analysis(game).await;
            if analysis.job == Some(state) {
                return analysis;
            }
            assert!(
                std::time::Instant::now() < deadline,
                "job stayed {:?}, wanted {state:?}",
                analysis.job
            );
            tokio::time::sleep(Duration::from_millis(2)).await;
        }
    }
}

const SIX_PLIES: &str = "e2e4 e7e5 g1f3 b8c6 f1c4 f8c5";
const WHITE_MATES: &str = "e2e4 e7e5 f1c4 b8c6 d1h5 g8f6 h5f7";
const BLACK_MATES: &str = "f2f3 e7e5 g2g4 d8h4";
const WHITE_STALEMATES: (&str, &str) = ("7k/8/6K1/8/8/8/8/5Q2 w - - 0 1", "f1f7");
const BLACK_STALEMATES: (&str, &str) = ("5q2/8/8/8/8/6k1/8/7K b - - 0 1", "f8f2");

struct Rig {
    f: Fixture,
    clock: Arc<ManualClock>,
    probe: Arc<ProbeStore>,
    engine: TestEngine,
    gateway: Arc<Gateway<TestEngine>>,
    context: Arc<Context>,
}

async fn rig() -> Rig {
    let f = fixture().await;
    let clock = ManualClock::new();
    let probe = ProbeStore::new(&f.store, &clock);
    let engine = TestEngine::new();
    let (gateway, context) = gateway(&f.store, engine.clone());
    Rig {
        f,
        clock,
        probe,
        engine,
        gateway,
        context,
    }
}

impl Rig {
    async fn start(&self) -> WorkerHandle {
        start(
            Arc::clone(&self.probe),
            Arc::clone(&self.gateway),
            Arc::clone(&self.clock),
        )
        .await
        .expect("worker ready")
    }

    /// Waits until the worker has no Store or context call outstanding and waits on its clock.
    /// (While a call is out, not every timer is registered yet.)
    async fn quiet(&self) {
        until("a quiet worker", || {
            self.probe.writes.load(Ordering::SeqCst) == 0
                && self.probe.reads.load(Ordering::SeqCst) == 0
                && self.context.reading.load(Ordering::SeqCst) == 0
                && self.clock.next_deadline().is_some()
        })
        .await;
    }

    /// From a quiet worker, moves time to the next thing it waits for.
    async fn step(&self) -> Duration {
        self.quiet().await;
        self.clock.step().await
    }

    async fn searching(&self, count: usize) {
        until("a search", || self.engine.searched().len() >= count).await;
    }

    async fn calls(&self, op: Op, count: usize) {
        until(&format!("{count} x {op:?}"), || {
            self.probe.count(op) >= count
        })
        .await;
    }
}

async fn stop(handle: WorkerHandle) -> StopReport {
    handle
        .stop(tokio::time::Instant::now() + Duration::from_secs(60))
        .await
}

const CLEAN: StopReport = StopReport {
    ended_unexpectedly: false,
    deadline_exceeded: false,
};

// ---- log capture -----------------------------------------------------------------------

/// One subscriber for the whole test binary (a scoped one races with the callsite cache of
/// tests on other threads). Each test runs on its own thread and sees only its own events.
#[derive(Clone, Default)]
struct Log(Arc<Mutex<Vec<(ThreadId, tracing::Level, String)>>>);

struct Message(String);

impl tracing::field::Visit for Message {
    fn record_debug(&mut self, field: &tracing::field::Field, value: &dyn std::fmt::Debug) {
        use std::fmt::Write;
        let _ = write!(self.0, "{}={value:?} ", field.name());
    }
}

impl tracing::Subscriber for Log {
    fn enabled(&self, _: &tracing::Metadata<'_>) -> bool {
        true
    }

    fn new_span(&self, _: &tracing::span::Attributes<'_>) -> tracing::span::Id {
        tracing::span::Id::from_u64(1)
    }

    fn record(&self, _: &tracing::span::Id, _: &tracing::span::Record<'_>) {}

    fn record_follows_from(&self, _: &tracing::span::Id, _: &tracing::span::Id) {}

    fn event(&self, event: &tracing::Event<'_>) {
        let mut message = Message(String::new());
        event.record(&mut message);
        self.0.lock().unwrap().push((
            std::thread::current().id(),
            *event.metadata().level(),
            message.0,
        ));
    }

    fn enter(&self, _: &tracing::span::Id) {}

    fn exit(&self, _: &tracing::span::Id) {}
}

impl Log {
    fn capture() -> &'static Log {
        static LOG: OnceLock<Log> = OnceLock::new();
        LOG.get_or_init(|| {
            let log = Log::default();
            tracing::subscriber::set_global_default(log.clone()).expect("one test subscriber");
            log
        })
    }

    fn has(&self, level: tracing::Level, text: &str) -> bool {
        let thread = std::thread::current().id();
        self.0
            .lock()
            .unwrap()
            .iter()
            .any(|(t, l, m)| *t == thread && *l == level && m.contains(text))
    }
}

// ---- evaluation rows -------------------------------------------------------------------

#[tokio::test]
async fn ut_app_07_stores_white_point_of_view_scores_losses_and_flags_per_ply() {
    let rig = rig().await;
    let game = rig.f.completed(100, SIX_PLIES).await;
    // Engine scores are from the side to move: White after an even number of moves.
    for (plies, score) in [
        (0, Score::Cp(20)),
        (1, Score::Cp(29)),
        (2, Score::Cp(21)),
        (3, Score::Cp(79)),
        (4, Score::Cp(221)),
        (5, Score::Mate(-3)),
        (6, Score::Mate(2)),
    ] {
        rig.engine.score(plies, score);
    }
    let worker = rig.start().await;
    let analysis = rig.f.until_job(game, JobState::Done).await;
    assert_eq!(stop(worker).await, CLEAN);

    assert_eq!(
        rig.engine.searched(),
        [0, 1, 2, 3, 4, 5, 6],
        "n + 1 searches"
    );
    assert_eq!((analysis.evaluated, analysis.total), (6, 6));
    let got: Vec<_> = analysis
        .evals
        .iter()
        .map(|r| (r.ply, r.cp, r.mate, r.cp_loss, r.flag))
        .collect();
    assert_eq!(
        got,
        [
            (1, Some(-29), None, Some(49), None),
            (2, Some(21), None, Some(50), Some(EvalFlag::Inaccuracy)),
            (3, Some(-79), None, Some(100), Some(EvalFlag::Mistake)),
            (4, Some(221), None, Some(300), Some(EvalFlag::Blunder)),
            (5, None, Some(3), None, None),
            (6, None, Some(2), None, None),
        ]
    );
    for row in &analysis.evals {
        assert_eq!(row.engine_version, "TestEngine 1");
        assert_eq!(row.depth, Some(7));
        assert!(row.best_uci.is_some());
    }
    assert_eq!(rig.probe.count(Op::Fail), 0);
    assert_eq!(rig.probe.most_writes.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn ut_app_44_checkmate_is_stored_without_a_search_for_either_mover() {
    for (line, plies) in [(WHITE_MATES, 7_usize), (BLACK_MATES, 4)] {
        for resumed in [false, true] {
            let rig = rig().await;
            let game = rig.f.completed(100, line).await;
            if resumed {
                for ply in 1..u32::try_from(plies).unwrap() {
                    rig.f
                        .store
                        .upsert_move_eval(stored(game, ply, Some(10), None))
                        .await
                        .unwrap();
                }
            }
            let worker = rig.start().await;
            let analysis = rig.f.until_job(game, JobState::Done).await;
            stop(worker).await;

            let expected: Vec<usize> = if resumed {
                Vec::new()
            } else {
                (0..plies).collect()
            };
            assert_eq!(
                rig.engine.searched(),
                expected,
                "the final position is not searched"
            );
            assert_eq!(analysis.evals.len(), plies);
            let last = analysis.evals.last().unwrap();
            assert_eq!(
                last,
                &MoveEvalRow {
                    game,
                    ply: u32::try_from(plies).unwrap(),
                    cp: None,
                    mate: Some(0),
                    best_uci: None,
                    cp_loss: Some(0),
                    flag: None,
                    depth: None,
                    engine_version: "TestEngine 1".to_owned(),
                }
            );
        }
    }
}

fn stored(game: GameId, ply: u32, cp: Option<i32>, mate: Option<i32>) -> MoveEvalRow {
    MoveEvalRow {
        game,
        ply,
        cp,
        mate,
        best_uci: None,
        cp_loss: None,
        flag: None,
        depth: Some(1),
        engine_version: "earlier".to_owned(),
    }
}

#[tokio::test]
async fn ut_app_45_stalemate_is_stored_without_a_search_for_either_mover() {
    // The score before the stalemating move, from the mover's side.
    for (before, cp_loss, flag) in [
        (Score::Cp(500), Some(500), Some(EvalFlag::Blunder)),
        (Score::Cp(-500), Some(0), None),
        (Score::Mate(1), None, Some(EvalFlag::Blunder)),
        (Score::Mate(-2), None, None),
    ] {
        for (start, line) in [WHITE_STALEMATES, BLACK_STALEMATES] {
            let rig = rig().await;
            let game = rig
                .f
                .add(100, GameStatus::Completed, Some(start), line)
                .await;
            rig.engine.score(0, before);
            let worker = rig.start().await;
            let analysis = rig.f.until_job(game, JobState::Done).await;
            stop(worker).await;

            assert_eq!(rig.engine.searched(), [0], "only the start position");
            assert_eq!(
                analysis.evals,
                [MoveEvalRow {
                    game,
                    ply: 1,
                    cp: Some(0),
                    mate: None,
                    best_uci: None,
                    cp_loss,
                    flag,
                    depth: None,
                    engine_version: "TestEngine 1".to_owned(),
                }],
                "{before:?} {line}"
            );
        }
    }
}

#[tokio::test]
async fn ut_app_46_imported_context_is_finished_and_a_broken_other_row_fails_closed() {
    let rig = rig().await;
    let imported = rig.f.add(100, GameStatus::Imported, None, "e2e4").await;
    let record = rig.f.store.get_game(imported).await.unwrap();
    assert_eq!(
        (record.white, record.black, record.mode, record.matchup),
        (None, None, None, None)
    );
    let context = rig
        .context
        .context(imported)
        .await
        .expect("imported context");
    assert!(context.state.is_finished());
    assert_eq!(context.turn, Side::Black);
    rig.gateway
        .request(
            EnginePurpose::BackgroundAnalysis { game_id: imported },
            SearchRequest::new(
                SearchPosition::Moves {
                    start: None,
                    moves: Vec::new(),
                },
                SearchLimits::new(SEARCH_TIME, None, None).unwrap(),
            ),
        )
        .await
        .expect("background analysis is granted");
    assert_eq!(rig.engine.searched().len(), 1);
    let audit = rig.gateway.audit();
    assert_eq!(audit.last().unwrap().purpose, "background_analysis");
    assert_eq!(audit.last().unwrap().decision, AuditDecision::Allowed);

    // The Store's constraints cannot hold such a row, so it is made from a good one.
    let completed = rig.f.completed(101, "e2e4").await;
    let good = rig.f.store.get_game(completed).await.unwrap();
    for broken in 0..4 {
        let mut record = good.clone();
        match broken {
            0 => record.mode = None,
            1 => record.matchup = None,
            2 => record.white = None,
            _ => record.black = None,
        }
        let engine = TestEngine::new();
        let gateway = EngineGateway::new(
            engine.clone(),
            Broken(rig.f.store.clone(), record),
            Arc::clone(&rig.context.registry),
        );
        let result = gateway
            .request(
                EnginePurpose::BackgroundAnalysis { game_id: completed },
                SearchRequest::new(
                    SearchPosition::Moves {
                        start: None,
                        moves: Vec::new(),
                    },
                    SearchLimits::new(SEARCH_TIME, None, None).unwrap(),
                ),
            )
            .await;
        assert!(matches!(
            result,
            Err(GatewayError::Context(ContextError::Unavailable))
        ));
        assert!(engine.searched().is_empty(), "no engine call");
    }
}

struct Broken(Store, GameRecord);

impl GameContextProvider for Broken {
    async fn context(&self, _game_id: GameId) -> Result<GameContext, ContextError> {
        crate::session::context_of(&self.0, self.1.clone(), Vec::new())
            .await
            .map_err(crate::session::context_error)
    }
}

impl LiveGameProvider for Broken {
    fn live_game(&self, _game_id: GameId) -> Option<chess_domain::Game> {
        None
    }
}

#[test]
fn only_busy_and_unavailable_context_reads_are_temporary() {
    use chess_store::{Entity, UnavailableCause};
    for error in [
        StoreError::Busy,
        StoreError::Unavailable {
            cause: UnavailableCause::DiskFull,
        },
    ] {
        assert_eq!(
            crate::session::context_error(error),
            ContextError::Transient
        );
    }
    for error in [
        StoreError::NotFound {
            entity: Entity::Game,
            id: uuid::Uuid::from_u128(1),
        },
        StoreError::Corrupt,
        StoreError::InvariantViolated,
    ] {
        assert_eq!(
            crate::session::context_error(error),
            ContextError::Unavailable
        );
    }
}

#[tokio::test]
async fn ct_app_38_an_imported_game_gets_one_evaluation_per_ply_and_is_done() {
    let f = fixture().await;
    let game = f.add(100, GameStatus::Imported, None, SIX_PLIES).await;
    let engine = TestEngine::new();
    let (gateway, _) = gateway(&f.store, engine.clone());
    // The production Store adapter and clock, no probes.
    let worker = start(
        Arc::new(f.store.clone()),
        gateway,
        Arc::new(TokioClock::new()),
    )
    .await
    .expect("worker ready");
    let analysis = f.until_job(game, JobState::Done).await;
    assert_eq!(stop(worker).await, CLEAN);
    assert_eq!((analysis.evaluated, analysis.total), (6, 6));
    assert_eq!(
        analysis.evals.iter().map(|r| r.ply).collect::<Vec<_>>(),
        [1, 2, 3, 4, 5, 6]
    );
    assert_eq!(engine.searched().len(), 7);
}

#[tokio::test]
async fn ct_app_12_a_game_in_progress_is_never_evaluated() {
    let rig = rig().await;
    let game = rig
        .f
        .add(100, GameStatus::InProgress, None, "e2e4 e7e5")
        .await;
    assert!(rig.f.store.enqueue_job(game).await.unwrap());
    let worker = rig.start().await;
    let analysis = rig.f.until_job(game, JobState::Failed).await;
    stop(worker).await;
    assert!(rig.engine.searched().is_empty());
    assert!(analysis.evals.is_empty());
    assert_eq!(rig.probe.count(Op::Upsert), 0);
}

#[tokio::test]
async fn ct_app_12_a_killed_worker_is_resumed_from_the_last_stored_ply() {
    let log = Log::capture();
    let rig = rig().await;
    let game = rig.f.completed(100, SIX_PLIES).await;
    // The task dies on the third row, as a killed worker would: the job stays `running`.
    rig.probe
        .once(Op::Upsert, &[Inject::Pass, Inject::Pass, Inject::Panic]);
    let first = rig.start().await;
    until("the unexpected end", || {
        log.has(tracing::Level::ERROR, "ended unexpectedly")
    })
    .await;
    assert!(stop(first).await.ended_unexpectedly);
    let partial = rig.f.analysis(game).await;
    assert_eq!((partial.evaluated, partial.total), (2, 6));
    assert_eq!(partial.job, Some(JobState::Running));

    rig.f.expire_leases();
    let before = rig.engine.searched().len();
    let second = rig.start().await;
    let analysis = rig.f.until_job(game, JobState::Done).await;
    stop(second).await;
    assert_eq!((analysis.evaluated, analysis.total), (6, 6));
    assert_eq!(
        rig.engine.searched()[before..],
        [3, 4, 5, 6],
        "stored plies are not searched again"
    );
}

#[tokio::test]
async fn an_engine_failure_writes_no_row_marks_the_job_failed_and_goes_on() {
    for reply in [
        Reply::Fail(EngineError::ProcessExited { code: None }),
        Reply::NoInfo,
    ] {
        let rig = rig().await;
        let first = rig.f.completed(100, "e2e4").await;
        let second = rig.f.completed(101, "d2d4").await;
        rig.engine.push(reply);
        let worker = rig.start().await;
        rig.f.until_job(first, JobState::Failed).await;
        rig.f.until_job(second, JobState::Done).await;
        stop(worker).await;
        assert!(rig.f.analysis(first).await.evals.is_empty());
    }
}

#[tokio::test]
async fn a_temporarily_unavailable_context_is_retried_not_failed() {
    let rig = rig().await;
    let game = rig.f.completed(100, "e2e4").await;
    rig.context.transient.store(2, Ordering::SeqCst);
    let worker = rig.start().await;
    // First delay 1 s, second 2 s.
    assert_eq!(rig.step().await, secs(1));
    assert_eq!(rig.step().await, secs(2));
    assert_eq!(rig.step().await, secs(3));
    rig.f.until_job(game, JobState::Done).await;
    stop(worker).await;
    assert_eq!(rig.probe.count(Op::Fail), 0);
}

#[tokio::test]
async fn a_busy_read_and_a_busy_completion_are_retried() {
    let rig = rig().await;
    let game = rig.f.completed(100, "e2e4").await;
    rig.probe.once(Op::Read, &[Inject::Busy]);
    rig.probe.once(Op::Complete, &[Inject::Busy]);
    let worker = rig.start().await;
    assert_eq!(rig.step().await, secs(1), "the read");
    assert_eq!(rig.step().await, secs(2), "the completion");
    rig.f.until_job(game, JobState::Done).await;
    stop(worker).await;
    assert_eq!(rig.probe.count(Op::Complete), 2);
    assert_eq!(rig.probe.count(Op::Upsert), 1);
    assert_eq!(rig.probe.count(Op::Fail), 0);
}

#[tokio::test]
async fn a_refused_row_marks_the_job_failed() {
    let rig = rig().await;
    let game = rig.f.completed(100, "e2e4").await;
    rig.probe.once(Op::Upsert, &[Inject::Refuse]);
    let worker = rig.start().await;
    rig.f.until_job(game, JobState::Failed).await;
    stop(worker).await;
    assert_eq!(rig.probe.count(Op::Upsert), 1);
}

#[tokio::test]
async fn a_permanent_read_error_is_not_retried_and_a_later_job_proceeds() {
    let rig = rig().await;
    let first = rig.f.completed(100, "e2e4").await;
    rig.probe.once(Op::Read, &[Inject::Refuse]);
    let worker = rig.start().await;
    rig.f.until_job(first, JobState::Failed).await;
    rig.quiet().await;
    assert_eq!(rig.probe.count(Op::Read), 1);
    assert_eq!(rig.probe.count(Op::Fail), 1);
    let later = rig.f.completed(101, "d2d4").await;
    rig.f.store.enqueue_job(later).await.unwrap();
    worker.wake();
    rig.f.until_job(later, JobState::Done).await;
    assert_eq!(stop(worker).await, CLEAN);
    assert_eq!(rig.f.analysis(first).await.job, Some(JobState::Failed));
}

#[tokio::test]
async fn the_production_adapter_requeues_a_persisted_failed_job_at_startup() {
    let f = fixture().await;
    let game = f.completed(100, "e2e4").await;
    f.store.enqueue_job(game).await.unwrap();
    assert_eq!(
        f.store.claim_job("earlier".to_owned()).await.unwrap(),
        Some(game)
    );
    f.store.fail_job(game, "earlier".to_owned()).await.unwrap();
    // A new start: the Store is closed and opened again.
    let Fixture {
        directory,
        wall,
        store,
    } = f;
    drop(store);
    let clock = Arc::clone(&wall);
    let options = StoreOptions::new(DataDir::new(directory.path()))
        .with_clock(Arc::new(move || clock.load(Ordering::SeqCst)));
    let f = Fixture {
        store: Store::open(options).await.expect("reopen test store").store,
        directory,
        wall,
    };
    assert_eq!(f.analysis(game).await.job, Some(JobState::Failed));
    let (gateway, _) = gateway(&f.store, TestEngine::new());
    // The production Store adapter and clock, no probes.
    let worker = start(
        Arc::new(f.store.clone()),
        gateway,
        Arc::new(TokioClock::new()),
    )
    .await
    .expect("worker ready");
    let analysis = f.until_job(game, JobState::Done).await;
    assert_eq!(stop(worker).await, CLEAN);
    assert_eq!((analysis.evaluated, analysis.total), (1, 1));
}

// ---- readiness and stop ----------------------------------------------------------------

#[tokio::test]
async fn ut_app_41_start_does_not_return_before_readiness() {
    let rig = rig().await;
    let open = rig.probe.gate(Op::Enqueue);
    let starting = tokio::spawn(start(
        Arc::clone(&rig.probe),
        Arc::clone(&rig.gateway),
        Arc::clone(&rig.clock),
    ));
    rig.calls(Op::Enqueue, 1).await;
    settle().await;
    assert!(!starting.is_finished(), "returned before readiness");
    assert_eq!(rig.probe.count(Op::Claim), 0);
    open.send_replace(true);
    let worker = starting.await.unwrap().expect("ready");
    assert_eq!(rig.probe.count(Op::Requeue), 1);
    assert_eq!(rig.probe.count(Op::Enqueue), 1);
    assert_eq!(stop(worker).await, CLEAN);
}

#[tokio::test]
async fn ut_app_41_a_worker_that_cannot_become_ready_gives_no_handle() {
    let rig = rig().await;
    rig.probe.once(Op::Requeue, &[Inject::Panic]);
    let result = start(
        Arc::clone(&rig.probe),
        Arc::clone(&rig.gateway),
        Arc::clone(&rig.clock),
    )
    .await;
    assert_eq!(result.err(), Some(WorkerStartError::EndedBeforeReady));
    assert_eq!(Arc::strong_count(&rig.probe), 1, "nothing is left running");
}

#[tokio::test]
async fn ut_app_42_an_idle_worker_claims_nothing_after_stop_and_is_joined() {
    let rig = rig().await;
    let worker = rig.start().await;
    rig.calls(Op::Claim, 1).await;
    // Idle: the 5 s tick claims again.
    assert_eq!(rig.step().await, IDLE_TICK);
    rig.calls(Op::Claim, 2).await;
    rig.quiet().await;
    // A wake-up claims without waiting for the tick.
    worker.wake();
    rig.calls(Op::Claim, 3).await;
    rig.quiet().await;
    assert_eq!(stop(worker).await, CLEAN);
    assert_eq!(
        Arc::strong_count(&rig.probe),
        1,
        "joined: the Store is released"
    );
    assert_eq!(Arc::strong_count(&rig.gateway), 1);
    let claims = rig.probe.count(Op::Claim);
    rig.clock.set(secs(1_000));
    settle().await;
    assert_eq!(rig.probe.count(Op::Claim), claims);
}

#[tokio::test]
async fn dropping_the_handle_also_stops_the_worker() {
    let rig = rig().await;
    drop(rig.start().await);
    until("the worker to end", || Arc::strong_count(&rig.probe) == 1).await;
}

#[tokio::test]
async fn ut_app_43_stop_during_a_ply_cancels_without_a_row_and_the_job_is_reclaimed() {
    let rig = rig().await;
    let game = rig.f.completed(100, "e2e4 e7e5").await;
    rig.engine.push(Reply::Hang);
    let first = rig.start().await;
    rig.searching(1).await;
    let calls = rig.probe.calls().len();
    assert_eq!(stop(first).await, CLEAN);
    assert_eq!(rig.engine.dropped(), 1, "the engine request is dropped");
    assert_eq!(rig.probe.writes_after(calls), [], "no write after stop");
    let left = rig.f.analysis(game).await;
    assert!(left.evals.is_empty());
    assert_eq!(left.job, Some(JobState::Running));
    let old_owner = rig
        .probe
        .calls()
        .iter()
        .find(|c| c.op == Op::Claim)
        .and_then(|c| c.owner.clone())
        .unwrap();

    // The lease is still fresh: a new worker gets nothing.
    let claims = rig.probe.count(Op::Claim);
    let second = rig.start().await;
    rig.calls(Op::Claim, claims + 1).await;
    rig.quiet().await;
    assert_eq!(rig.engine.searched().len(), 1);
    rig.f.expire_leases();
    rig.step().await;
    rig.f.until_job(game, JobState::Done).await;
    stop(second).await;
    assert_eq!(rig.f.analysis(game).await.evals.len(), 2);
    for result in [
        rig.f.store.job_heartbeat(game, old_owner.clone()).await,
        rig.f.store.complete_job(game, old_owner.clone()).await,
        rig.f.store.fail_job(game, old_owner.clone()).await,
    ] {
        assert!(matches!(result, Err(StoreError::NotOwner)));
    }
}

async fn stop_with_read_outstanding(
    rig: &Rig,
    worker: WorkerHandle,
    outstanding: &AtomicUsize,
    open: watch::Sender<bool>,
) {
    let calls = rig.probe.calls().len();
    let mut stop_requested = worker.stop.subscribe();
    let stopping = tokio::spawn(worker.stop(tokio::time::Instant::now()));
    stop_requested
        .wait_for(|requested| *requested)
        .await
        .unwrap();
    // The worker drops its heartbeat timer when it observes stop, before draining the read.
    until("the worker to observe stop", || {
        rig.clock.next_deadline().is_none()
    })
    .await;
    assert_eq!(outstanding.load(Ordering::SeqCst), 1);
    assert!(!stopping.is_finished());
    assert!(rig.engine.searched().is_empty());

    open.send_replace(true);
    let report = tokio::time::timeout(Duration::from_secs(60), stopping)
        .await
        .expect("the worker must join once the read is released")
        .unwrap();
    assert_eq!(
        report,
        StopReport {
            ended_unexpectedly: false,
            deadline_exceeded: true,
        }
    );
    assert_eq!(outstanding.load(Ordering::SeqCst), 0);
    assert_eq!(
        rig.probe.calls().len(),
        calls,
        "no further worker Store call"
    );
    assert!(rig.engine.searched().is_empty());
}

#[tokio::test]
async fn ut_app_43_stop_drains_an_outstanding_direct_store_read() {
    let rig = rig().await;
    rig.f.completed(100, "e2e4").await;
    let open = rig.probe.gate(Op::Read);
    let worker = rig.start().await;
    rig.calls(Op::Read, 1).await;
    stop_with_read_outstanding(&rig, worker, &rig.probe.reads, open).await;
}

#[tokio::test]
async fn ut_app_43_stop_drains_gateway_context_before_search() {
    let rig = rig().await;
    rig.f.completed(100, "e2e4").await;
    let (open, gate) = watch::channel(false);
    *rig.context.gate.lock().unwrap() = Some(gate);
    let worker = rig.start().await;
    until("the gateway to start reading context", || {
        rig.context.reading.load(Ordering::SeqCst) == 1
    })
    .await;
    stop_with_read_outstanding(&rig, worker, &rig.context.reading, open).await;
}

#[tokio::test]
async fn ut_app_43_stop_drains_a_read_even_after_heartbeat_loses_ownership() {
    let rig = rig().await;
    let game = rig.f.completed(100, "e2e4").await;
    let open = rig.probe.gate(Op::Read);
    let worker = rig.start().await;
    rig.calls(Op::Read, 1).await;

    rig.f.expire_leases();
    assert_eq!(
        rig.f.store.claim_job("other".to_owned()).await.unwrap(),
        Some(game)
    );
    rig.clock.step().await;
    rig.calls(Op::Beat, 1).await;
    until("the heartbeat to return", || {
        rig.probe.writes.load(Ordering::SeqCst) == 0
    })
    .await;
    assert_eq!(rig.probe.reads.load(Ordering::SeqCst), 1);
    stop_with_read_outstanding(&rig, worker, &rig.probe.reads, open).await;
}

#[tokio::test]
async fn ut_app_43_a_row_already_sent_is_awaited_past_the_deadline_and_nothing_follows() {
    let rig = rig().await;
    let game = rig.f.completed(100, "e2e4 e7e5").await;
    let open = rig.probe.gate(Op::Upsert);
    let worker = rig.start().await;
    rig.calls(Op::Upsert, 1).await;
    let calls = rig.probe.calls().len();
    let stopping = tokio::spawn(worker.stop(tokio::time::Instant::now()));
    settle().await;
    assert!(
        !stopping.is_finished(),
        "stop returned with a write outstanding"
    );
    open.send_replace(true);
    let report = stopping.await.unwrap();
    assert_eq!(
        report,
        StopReport {
            ended_unexpectedly: false,
            deadline_exceeded: true
        }
    );
    assert_eq!(
        rig.probe.writes_after(calls),
        [],
        "ut_app_50: nothing after the deadline"
    );
    assert_eq!(
        rig.f.analysis(game).await.evals.len(),
        1,
        "one complete row"
    );
}

#[tokio::test]
async fn ut_app_43_stop_drops_the_engine_request_while_a_heartbeat_is_in_flight() {
    let rig = rig().await;
    rig.f.completed(100, "e2e4").await;
    rig.engine.push(Reply::Hang);
    let open = rig.probe.gate(Op::Beat);
    let worker = rig.start().await;
    rig.searching(1).await;
    rig.clock.step().await;
    rig.calls(Op::Beat, 1).await;
    let calls = rig.probe.calls().len();
    let stopping = tokio::spawn(stop(worker));
    until("the engine request to be dropped", || {
        rig.engine.dropped() == 1
    })
    .await;
    settle().await;
    assert!(!stopping.is_finished(), "the sent heartbeat is awaited");
    open.send_replace(true);
    assert_eq!(stopping.await.unwrap(), CLEAN);
    assert_eq!(rig.probe.writes_after(calls), []);
}

// ---- heartbeat -------------------------------------------------------------------------

#[tokio::test]
async fn ut_app_47_a_held_job_is_heartbeated_every_two_seconds_and_after_each_ply() {
    let rig = rig().await;
    let game = rig.f.completed(100, "e2e4 e7e5").await;
    rig.engine.push(Reply::Hang);
    // The third heartbeat is refused as busy: tried again at the next tick, not after 1 s.
    rig.probe
        .once(Op::Beat, &[Inject::Pass, Inject::Pass, Inject::Busy]);
    let worker = rig.start().await;
    rig.searching(1).await;
    rig.clock.set(Duration::from_millis(1_999));
    settle().await;
    assert_eq!(rig.probe.count(Op::Beat), 0);
    for beat in 1..=7 {
        assert_eq!(rig.step().await, secs(2 * beat));
        rig.calls(Op::Beat, usize::try_from(beat).unwrap()).await;
    }
    assert_eq!(
        rig.probe.times(Op::Beat),
        (1..=7).map(|n| secs(2 * n)).collect::<Vec<_>>()
    );
    let calls = rig.probe.calls().len();
    rig.engine.release();
    rig.f.until_job(game, JobState::Done).await;
    assert_eq!(
        rig.probe.writes_after(calls)[..5],
        [Op::Upsert, Op::Beat, Op::Upsert, Op::Beat, Op::Complete]
    );
    stop(worker).await;
    assert_eq!(rig.probe.most_writes.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn ut_app_47_a_write_in_backoff_does_not_delay_the_heartbeat() {
    let rig = rig().await;
    let game = rig.f.completed(100, "e2e4").await;
    rig.probe.always(Op::Upsert, Inject::Busy);
    let worker = rig.start().await;
    rig.calls(Op::Upsert, 1).await;
    while rig.clock.now() < secs(61) {
        rig.step().await;
        rig.quiet().await;
    }
    assert_eq!(
        rig.probe.times(Op::Upsert),
        [0, 1, 3, 7, 15, 31, 61].map(secs),
        "ut_app_49: 1 s doubling, capped at 30 s"
    );
    assert_eq!(
        rig.probe.times(Op::Beat),
        (1..=30).map(|n| secs(2 * n)).collect::<Vec<_>>()
    );
    assert_eq!(rig.probe.most_writes.load(Ordering::SeqCst), 1);
    // `stop` interrupts the backoff without any time passing.
    assert_eq!(stop(worker).await, CLEAN);
    assert_eq!(rig.f.analysis(game).await.job, Some(JobState::Running));
}

#[tokio::test]
async fn ut_app_47_a_heartbeat_due_during_a_write_goes_before_the_retry() {
    let rig = rig().await;
    let game = rig.f.completed(100, "e2e4").await;
    let open = rig.probe.gate(Op::Upsert);
    rig.probe.once(Op::Upsert, &[Inject::Busy]);
    let worker = rig.start().await;
    rig.calls(Op::Upsert, 1).await;
    // Three ticks pass while the write is outstanding.
    rig.clock.set(secs(7));
    settle().await;
    assert_eq!(rig.probe.count(Op::Beat), 0, "one write at a time");
    let calls = rig.probe.calls().len();
    open.send_replace(true);
    rig.calls(Op::Beat, 1).await;
    rig.quiet().await;
    assert_eq!(
        rig.probe.writes_after(calls),
        [Op::Beat],
        "ticks do not pile up"
    );
    assert_eq!(rig.step().await, secs(8), "then the 1 s retry");
    rig.f.until_job(game, JobState::Done).await;
    stop(worker).await;
    assert_eq!(
        rig.probe.writes_after(calls)[..3],
        [Op::Beat, Op::Upsert, Op::Beat]
    );
    assert_eq!(rig.probe.most_writes.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn ut_app_47_and_50_after_not_owner_nothing_is_written_and_a_later_claim_follows() {
    let rig = rig().await;
    let game = rig.f.completed(100, "e2e4").await;
    rig.engine.push(Reply::Hang);
    let worker = rig.start().await;
    rig.searching(1).await;
    // Another owner takes the job once the lease is stale.
    rig.f.expire_leases();
    assert_eq!(
        rig.f.store.claim_job("other".to_owned()).await.unwrap(),
        Some(game)
    );
    let calls = rig.probe.calls().len();
    rig.step().await;
    until("the request to be dropped", || rig.engine.dropped() == 1).await;
    // The reply would be ready now: it must not be stored.
    rig.engine.release();
    rig.quiet().await;
    assert_eq!(rig.probe.writes_after(calls), [Op::Beat]);
    rig.step().await;
    until("a later claim", || {
        rig.probe.writes_after(calls).contains(&Op::Claim)
    })
    .await;
    stop(worker).await;
    assert_eq!(rig.probe.count(Op::Upsert), 0);
    assert_eq!(rig.probe.count(Op::Fail), 0);
    rig.f
        .store
        .job_heartbeat(game, "other".to_owned())
        .await
        .unwrap();
}

#[tokio::test]
async fn ut_app_50_a_lost_job_found_before_a_row_is_sent_gets_no_row() {
    let rig = rig().await;
    let game = rig.f.completed(100, "e2e4").await;
    rig.engine.push(Reply::Hang);
    let open = rig.probe.gate(Op::Beat);
    let worker = rig.start().await;
    rig.searching(1).await;
    rig.f.expire_leases();
    rig.f.store.claim_job("other".to_owned()).await.unwrap();
    rig.clock.step().await;
    rig.calls(Op::Beat, 1).await;
    // The result arrives while the heartbeat is still out.
    rig.engine.release();
    settle().await;
    open.send_replace(true);
    rig.quiet().await;
    stop(worker).await;
    assert_eq!(rig.probe.count(Op::Upsert), 0);
    assert!(rig.f.analysis(game).await.evals.is_empty());
}

// ---- engine purpose --------------------------------------------------------------------

#[tokio::test]
async fn ut_app_48_background_purpose_and_the_same_ply_again_after_preemption() {
    let rig = rig().await;
    let game = rig.f.completed(100, "e2e4").await;
    rig.engine
        .push(Reply::Fail(EngineError::Preempted { partial: None }));
    let worker = rig.start().await;
    rig.f.until_job(game, JobState::Done).await;
    stop(worker).await;
    assert_eq!(rig.engine.searched(), [0, 0, 1]);
    assert!(
        rig.engine
            .0
            .priorities
            .lock()
            .unwrap()
            .iter()
            .all(|p| *p == AnalysisPriority::Background)
    );
    let audit = rig.gateway.audit();
    assert_eq!(audit.len(), 3);
    assert!(
        audit
            .iter()
            .all(|e| e.purpose == "background_analysis" && e.decision == AuditDecision::Allowed)
    );
    assert_eq!(rig.probe.count(Op::Fail), 0);
    assert_eq!(rig.probe.count(Op::Upsert), 1);
}

// ---- readiness duties and retry --------------------------------------------------------

#[tokio::test]
async fn ut_app_49_ready_with_no_engine_and_failing_enqueues_which_are_retried() {
    let log = Log::capture();
    let rig = rig().await;
    *rig.engine.0.available.lock().unwrap() = false;
    rig.probe.once(Op::Requeue, &[Inject::Busy]);
    rig.probe.always(Op::Enqueue, Inject::Busy);
    let worker = rig.start().await;
    assert!(rig.engine.searched().is_empty());
    assert!(log.has(tracing::Level::WARN, "requeue of failed analysis jobs"));
    assert!(log.has(tracing::Level::WARN, "queueing unevaluated games"));
    while rig.probe.count(Op::Enqueue) < 8 {
        rig.quiet().await;
        rig.step().await;
        rig.quiet().await;
    }
    assert_eq!(
        rig.probe.times(Op::Enqueue),
        [0, 1, 3, 7, 15, 31, 61, 91].map(secs)
    );
    assert_eq!(rig.probe.times(Op::Requeue), [0, 1].map(secs));
    rig.probe.clear(Op::Enqueue);
    while rig.probe.count(Op::Enqueue) < 9 {
        rig.step().await;
        rig.quiet().await;
    }
    for _ in 0..20 {
        rig.step().await;
        rig.quiet().await;
    }
    assert_eq!(
        rig.probe.count(Op::Enqueue),
        9,
        "not repeated after success"
    );
    assert_eq!(stop(worker).await, CLEAN, "stop interrupts the idle wait");
}

#[tokio::test]
async fn ut_app_49_claim_retries_back_off_and_stop_interrupts_them() {
    let rig = rig().await;
    rig.probe.always(Op::Claim, Inject::Busy);
    let worker = rig.start().await;
    rig.calls(Op::Claim, 1).await;
    while rig.probe.count(Op::Claim) < 8 {
        // A wake-up does not shorten a backoff.
        worker.wake();
        rig.step().await;
        rig.quiet().await;
    }
    assert_eq!(
        rig.probe.times(Op::Claim),
        [0, 1, 3, 7, 15, 31, 61, 91].map(secs)
    );
    assert_eq!(stop(worker).await, CLEAN);
}

#[tokio::test]
async fn ut_app_49_owners_differ_and_the_provisional_timing_is_as_written() {
    let rig = rig().await;
    for claims in [1, 2] {
        let worker = rig.start().await;
        rig.calls(Op::Claim, claims).await;
        stop(worker).await;
    }
    let owners: Vec<_> = rig
        .probe
        .calls()
        .into_iter()
        .filter(|c| c.op == Op::Claim)
        .map(|c| c.owner.unwrap())
        .collect();
    assert_ne!(owners[0], owners[1]);
    assert_eq!(
        (HEARTBEAT_EVERY, IDLE_TICK, BACKOFF_START, BACKOFF_CAP),
        (secs(2), secs(5), secs(1), secs(30))
    );
    assert_eq!(SEARCH_TIME, Duration::from_millis(200));
}

#[tokio::test]
async fn ut_app_49_an_unexpected_end_after_readiness_is_logged_as_an_error() {
    let log = Log::capture();
    let rig = rig().await;
    rig.probe.once(Op::Claim, &[Inject::Panic]);
    let worker = rig.start().await;
    until("the error", || {
        log.has(tracing::Level::ERROR, "ended unexpectedly")
    })
    .await;
    assert!(stop(worker).await.ended_unexpectedly);
}

// ---- the real engine pool --------------------------------------------------------------

/// A UCI engine in `sh` for `BLACK_MATES`. It answers a search only when told to `stop`, and
/// writes every command it reads to a file.
fn shell_engine(directory: &Path) -> (PathBuf, PathBuf) {
    use std::os::unix::fs::PermissionsExt;
    let script = directory.join("engine.sh");
    let seen = directory.join("engine.log");
    let text = format!(
        r#"#!/bin/sh
best=e2e4
while IFS= read -r line; do
  printf '%s\n' "$line" >> '{}'
  case "$line" in
    uci) echo "id name ShellFake 1"; echo uciok ;;
    isready) echo readyok ;;
    position*"f2f3 e7e5 g2g4") best=d8h4 ;;
    position*"f2f3 e7e5") best=g2g4 ;;
    position*"f2f3") best=e7e5 ;;
    position*) best=e2e4 ;;
    stop) echo "info depth 5 score cp 10 pv $best"; echo "bestmove $best" ;;
    quit) exit 0 ;;
  esac
done
"#,
        seen.display()
    );
    std::fs::write(&script, text).unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o700)).unwrap();
    (script, seen)
}

fn pool(binary: PathBuf) -> EnginePool {
    let config = EngineConfig {
        handshake_timeout: Duration::from_secs(30),
        ..EngineConfig::default()
    };
    EnginePool::new(
        config,
        LocatedBinary {
            path: binary,
            source: BinarySource::Override,
        },
        Arc::new(ProcessSpawner::new()),
    )
    .expect("engine pool")
}

#[tokio::test]
async fn ct_app_12_the_worker_yields_to_an_interactive_request_on_the_real_pool() {
    let f = fixture().await;
    let game = f.completed(100, BLACK_MATES).await;
    let (binary, _) = shell_engine(f.directory.path());
    let engines = pool(binary);
    let (gateway, _) = gateway(&f.store, engines.clone());
    let worker = start(
        Arc::new(f.store.clone()),
        Arc::clone(&gateway),
        Arc::new(TokioClock::new()),
    )
    .await
    .expect("worker ready");
    until("a background search", || !gateway.audit().is_empty()).await;
    // Long enough for the handshake and `go`; the first search then runs until stopped.
    tokio::time::sleep(Duration::from_millis(400)).await;
    gateway
        .request(
            EnginePurpose::PostGameAnalysis { game_id: game },
            SearchRequest::new(
                SearchPosition::Moves {
                    start: None,
                    moves: Vec::new(),
                },
                SearchLimits::new(SEARCH_TIME, None, None).unwrap(),
            ),
        )
        .await
        .expect("interactive analysis");
    let analysis = f.until_job(game, JobState::Done).await;
    assert_eq!(stop(worker).await, CLEAN);
    engines.shutdown().await;

    assert_eq!((analysis.evaluated, analysis.total), (4, 4));
    assert!(
        analysis
            .evals
            .iter()
            .all(|r| r.engine_version == "ShellFake 1")
    );
    assert_eq!(analysis.evals[3].mate, Some(0));
    let background = gateway
        .audit()
        .iter()
        .filter(|e| e.purpose == "background_analysis")
        .count();
    assert!(
        background > 4,
        "4 positions need searching; a preempted one is searched twice, saw {background}"
    );
    assert!(
        gateway
            .audit()
            .iter()
            .all(|e| e.decision == AuditDecision::Allowed)
    );
}

#[tokio::test]
async fn ut_app_50_a_terminal_only_resume_starts_the_engine_and_sends_no_search() {
    let f = fixture().await;
    let game = f.completed(100, BLACK_MATES).await;
    for ply in 1..4 {
        f.store
            .upsert_move_eval(stored(game, ply, Some(-10), None))
            .await
            .unwrap();
    }
    let (binary, seen) = shell_engine(f.directory.path());
    let engines = pool(binary);
    let (gateway, _) = gateway(&f.store, engines.clone());
    let worker = start(
        Arc::new(f.store.clone()),
        Arc::clone(&gateway),
        Arc::new(TokioClock::new()),
    )
    .await
    .expect("worker ready");
    let analysis = f.until_job(game, JobState::Done).await;
    stop(worker).await;
    engines.shutdown().await;

    let last = &analysis.evals[3];
    assert_eq!(
        (last.cp, last.mate, last.cp_loss, last.flag),
        (None, Some(0), Some(0), None)
    );
    assert_eq!(last.engine_version, "ShellFake 1");
    let commands = std::fs::read_to_string(seen).unwrap();
    assert!(commands.lines().any(|l| l == "uci"));
    assert!(
        !commands
            .lines()
            .any(|l| l.starts_with("position") || l.starts_with("go")),
        "{commands}"
    );
    assert!(gateway.audit().is_empty(), "no search was requested");
}

#[tokio::test]
async fn ut_app_50_with_no_engine_a_terminal_ply_gets_no_row_and_the_job_fails() {
    let f = fixture().await;
    let game = f.completed(100, BLACK_MATES).await;
    for ply in 1..4 {
        f.store
            .upsert_move_eval(stored(game, ply, Some(-10), None))
            .await
            .unwrap();
    }
    let (gateway, _) = gateway(&f.store, pool(f.directory.path().join("missing")));
    let worker = start(
        Arc::new(f.store.clone()),
        gateway,
        Arc::new(TokioClock::new()),
    )
    .await
    .expect("worker ready");
    let analysis = f.until_job(game, JobState::Failed).await;
    stop(worker).await;
    assert_eq!(analysis.evals.len(), 3);
}
