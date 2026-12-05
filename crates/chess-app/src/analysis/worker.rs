//! DD-APP-13 `AnalysisWorker`, behind a crate-private handle (SDD-chess-app 11.9 C1 to C7 and
//! the desk-check rulings 1 and 2). One task per process claims analysis jobs of finished games
//! and stores one evaluation per ply.
//!
//! Rules that shape the code:
//! - At most one Store write is outstanding, and a write that has been sent is always awaited:
//!   `stop` never drops it (dropping would not remove the queued job).
//! - A pending Store read is also awaited before the worker exits. The engine search can be
//!   cancelled independently of the gateway's Store context lookup.
//! - No Store write is sent once the worker has seen `stop`, and none for a job after
//!   `NotOwner`. `upsert_move_eval` is not owner-checked, so this rule is the worker's own.
//! - While a job is held, the heartbeat runs on its own timer. Retry backoff never delays it.

use std::future::{Future, pending, poll_fn};
use std::pin::{Pin, pin};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use chess_domain::{GameId, GameStatus};
use chess_engine::{
    EngineError, ErrorClass, Score, SearchLimits, SearchPosition, SearchRequest, UciMove,
};
use chess_rules::{Fen, Move, Position};
use chess_store::{
    GameAnalysis, GameRecord, LEASE_BEAT_EVERY, MoveEvalRow, MoveRow, Store, StoreError,
};
use thiserror::Error;
use tokio::sync::{Notify, oneshot, watch};
use tokio::task::JoinHandle;

use crate::analysis::flags::assess;
use crate::gateway::{
    AnalysisUsedSink, ContextError, EngineFactory, EngineGateway, GameContextProvider,
    GatewayError, LiveGameProvider,
};

/// Heartbeat period while a job is held (C3; the Store's own constant, `ESTIMATE`).
pub(crate) const HEARTBEAT_EVERY: Duration = LEASE_BEAT_EVERY;
/// Idle wake-up (C6, `ESTIMATE`).
pub(crate) const IDLE_TICK: Duration = Duration::from_secs(5);
/// First retry delay after a busy or unavailable Store (C6, `ESTIMATE`, provisional pending
/// `chess-a0r.3.154`).
pub(crate) const BACKOFF_START: Duration = Duration::from_secs(1);
/// Longest retry delay (C6, `ESTIMATE`, provisional pending `chess-a0r.3.154`).
pub(crate) const BACKOFF_CAP: Duration = Duration::from_secs(30);
/// Search time per position ([A] §4.8).
pub(crate) const SEARCH_TIME: Duration = Duration::from_millis(200);

/// Monotonic time for the worker's timers, so that tests can drive them.
pub(crate) trait WorkerClock: Send + Sync + 'static {
    /// Time since an arbitrary fixed origin.
    fn now(&self) -> Duration;
    /// Completes once `now() >= at`.
    fn sleep_until(&self, at: Duration) -> impl Future<Output = ()> + Send;
}

pub(crate) struct TokioClock {
    origin: tokio::time::Instant,
}

impl TokioClock {
    pub(crate) fn new() -> Self {
        Self {
            origin: tokio::time::Instant::now(),
        }
    }
}

impl WorkerClock for TokioClock {
    fn now(&self) -> Duration {
        self.origin.elapsed()
    }

    async fn sleep_until(&self, at: Duration) {
        tokio::time::sleep(at.saturating_sub(self.now())).await;
    }
}

/// The Store calls the worker makes. A crate-private seam over the existing `Store` methods, so
/// that tests can observe the calls and make them fail; it adds nothing to the Store.
pub(crate) trait WorkerStore: Send + Sync + 'static {
    fn enqueue_failed_once_per_start(&self)
    -> impl Future<Output = Result<u32, StoreError>> + Send;
    fn enqueue_unevaluated_games(&self) -> impl Future<Output = Result<u32, StoreError>> + Send;
    fn claim_job(
        &self,
        owner: String,
    ) -> impl Future<Output = Result<Option<GameId>, StoreError>> + Send;
    fn job_heartbeat(
        &self,
        game: GameId,
        owner: String,
    ) -> impl Future<Output = Result<(), StoreError>> + Send;
    fn complete_job(
        &self,
        game: GameId,
        owner: String,
    ) -> impl Future<Output = Result<(), StoreError>> + Send;
    fn fail_job(
        &self,
        game: GameId,
        owner: String,
    ) -> impl Future<Output = Result<(), StoreError>> + Send;
    fn upsert_move_eval(
        &self,
        eval: MoveEvalRow,
    ) -> impl Future<Output = Result<(), StoreError>> + Send;
    fn get_game(&self, game: GameId)
    -> impl Future<Output = Result<GameRecord, StoreError>> + Send;
    fn game_moves(
        &self,
        game: GameId,
    ) -> impl Future<Output = Result<Vec<MoveRow>, StoreError>> + Send;
    fn get_game_analysis(
        &self,
        game: GameId,
    ) -> impl Future<Output = Result<GameAnalysis, StoreError>> + Send;
}

impl WorkerStore for Store {
    async fn enqueue_failed_once_per_start(&self) -> Result<u32, StoreError> {
        Store::enqueue_failed_once_per_start(self).await
    }

    async fn enqueue_unevaluated_games(&self) -> Result<u32, StoreError> {
        Store::enqueue_unevaluated_games(self).await
    }

    async fn claim_job(&self, owner: String) -> Result<Option<GameId>, StoreError> {
        Store::claim_job(self, owner).await
    }

    async fn job_heartbeat(&self, game: GameId, owner: String) -> Result<(), StoreError> {
        Store::job_heartbeat(self, game, owner).await
    }

    async fn complete_job(&self, game: GameId, owner: String) -> Result<(), StoreError> {
        Store::complete_job(self, game, owner).await
    }

    async fn fail_job(&self, game: GameId, owner: String) -> Result<(), StoreError> {
        Store::fail_job(self, game, owner).await
    }

    async fn upsert_move_eval(&self, eval: MoveEvalRow) -> Result<(), StoreError> {
        Store::upsert_move_eval(self, eval).await
    }

    async fn get_game(&self, game: GameId) -> Result<GameRecord, StoreError> {
        Store::get_game(self, game).await
    }

    async fn game_moves(&self, game: GameId) -> Result<Vec<MoveRow>, StoreError> {
        Store::game_moves(self, game).await
    }

    async fn get_game_analysis(&self, game: GameId) -> Result<GameAnalysis, StoreError> {
        Store::get_game_analysis(self, game).await
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub(crate) enum WorkerStartError {
    #[error("the analysis worker ended before it was ready")]
    EndedBeforeReady,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct StopReport {
    /// The worker task panicked, or had ended without being asked to.
    pub(crate) ended_unexpectedly: bool,
    /// The join took longer than the deadline. The join still completed: the Store's lifetime
    /// takes precedence over the estimate (IFP-APP-05).
    pub(crate) deadline_exceeded: bool,
}

/// Owned by Core. Dropping it also asks the worker to stop, without waiting.
pub(crate) struct WorkerHandle {
    stop: watch::Sender<bool>,
    wake: Arc<Notify>,
    supervisor: JoinHandle<bool>,
}

impl WorkerHandle {
    /// A job may have been queued: look now instead of at the next idle tick.
    pub(crate) fn wake(&self) {
        self.wake.notify_one();
    }

    /// The signal behind [`Self::wake`], for a part that queues jobs without owning the handle.
    pub(crate) fn wake_signal(&self) -> Arc<Notify> {
        Arc::clone(&self.wake)
    }

    /// Asks the worker to stop claiming, without waiting. [`Self::stop`] still joins it.
    pub(crate) fn request_stop(&self) {
        self.stop.send_replace(true);
    }

    /// Asks the worker to stop and returns after it has been joined. When this returns, the
    /// worker holds no reference to the Store or the gateway and has no Store call outstanding.
    pub(crate) async fn stop(self, deadline: tokio::time::Instant) -> StopReport {
        self.request_stop();
        let ended_unexpectedly = self.supervisor.await.unwrap_or(true);
        let deadline_exceeded = tokio::time::Instant::now() > deadline;
        if deadline_exceeded {
            tracing::warn!("analysis worker stopped after the shutdown deadline");
        }
        StopReport {
            ended_unexpectedly,
            deadline_exceeded,
        }
    }
}

/// Starts the worker and returns once it is ready (C6): the task runs, it has an owner string of
/// its own, and both enqueue calls have been attempted. It does not contact the engine and does
/// not wait for a claim. A failed enqueue is logged and retried later.
pub(crate) async fn start<S, F, P, A, C>(
    store: Arc<S>,
    gateway: Arc<EngineGateway<F, P, A>>,
    clock: Arc<C>,
) -> Result<WorkerHandle, WorkerStartError>
where
    S: WorkerStore,
    F: EngineFactory + 'static,
    F::Handle: 'static,
    P: GameContextProvider + LiveGameProvider + 'static,
    A: AnalysisUsedSink + 'static,
    C: WorkerClock,
{
    let (stop, stop_requested) = watch::channel(false);
    let wake = Arc::new(Notify::new());
    let (ready, is_ready) = oneshot::channel();
    let worker = Worker {
        deps: Arc::new(Deps {
            store,
            gateway,
            clock,
            owner: new_owner(),
            wake: Arc::clone(&wake),
        }),
        stop: stop_requested.clone(),
        requeue_failed_due: true,
        enqueue_unevaluated_due: true,
        enqueue_backoff: Backoff::default(),
        enqueue_not_before: Duration::ZERO,
    };
    let task = tokio::spawn(worker.run(ready));
    let supervisor = tokio::spawn(async move {
        let result = task.await;
        let unexpected = result.is_err() || !is_stopping(&stop_requested);
        if unexpected {
            tracing::error!("analysis worker ended unexpectedly; play is not affected");
        }
        unexpected
    });
    match is_ready.await {
        Ok(()) => Ok(WorkerHandle {
            stop,
            wake,
            supervisor,
        }),
        Err(_) => {
            // Join before reporting the failure, so that nothing is left running.
            stop.send_replace(true);
            let _ = supervisor.await;
            Err(WorkerStartError::EndedBeforeReady)
        }
    }
}

/// Unique to a worker instance: process id, start time and a per-process counter.
fn new_owner() -> String {
    static INSTANCE: AtomicU64 = AtomicU64::new(0);
    let instance = INSTANCE.fetch_add(1, Ordering::Relaxed);
    let started = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    format!("analysis:{}:{started}:{instance}", std::process::id())
}

/// True when `stop` was called or the handle is gone.
fn is_stopping(stop: &watch::Receiver<bool>) -> bool {
    *stop.borrow() || stop.has_changed().is_err()
}

async fn stop_signal(mut stop: watch::Receiver<bool>) {
    // An error means the handle is gone, which also means stop.
    let _ = stop.wait_for(|requested| *requested).await;
}

/// The output of the future in `slot`; never completes when the slot is empty.
async fn poll_slot<F: Future>(slot: &mut Option<Pin<Box<F>>>) -> F::Output {
    match slot {
        Some(future) => future.await,
        None => pending().await,
    }
}

/// The failures that are retried (C6).
fn is_transient(error: &StoreError) -> bool {
    matches!(error, StoreError::Busy | StoreError::Unavailable { .. })
}

#[derive(Debug, Default)]
struct Backoff {
    last: Option<Duration>,
}

impl Backoff {
    fn next_delay(&mut self) -> Duration {
        let next = self.last.map_or(BACKOFF_START, |last| {
            last.saturating_mul(2).min(BACKOFF_CAP)
        });
        self.last = Some(next);
        next
    }
}

struct Deps<S, F, P, A, C>
where
    F: EngineFactory,
    A: AnalysisUsedSink,
{
    store: Arc<S>,
    gateway: Arc<EngineGateway<F, P, A>>,
    clock: Arc<C>,
    owner: String,
    wake: Arc<Notify>,
}

struct Worker<S, F, P, A, C>
where
    F: EngineFactory,
    A: AnalysisUsedSink,
{
    deps: Arc<Deps<S, F, P, A, C>>,
    stop: watch::Receiver<bool>,
    requeue_failed_due: bool,
    enqueue_unevaluated_due: bool,
    enqueue_backoff: Backoff,
    enqueue_not_before: Duration,
}

/// A claimed job.
struct Lease {
    game: GameId,
    next_beat: Duration,
}

/// Why the worker leaves a job without ending it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Halt {
    Stop,
    /// `NotOwner` (or the game is gone): nothing more is written for the job.
    Lost,
}

enum Fault {
    Halt(Halt),
    /// The job cannot be finished now; the code goes to the log and the job is marked failed.
    Failed(&'static str),
}

impl From<Halt> for Fault {
    fn from(halt: Halt) -> Self {
        Self::Halt(halt)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum JobEnd {
    /// The job is `done` or `failed`: claim the next one at once.
    Ended,
    /// The job was left as it is: wait before claiming again.
    Left,
}

/// The evaluation of one position, from White's point of view.
struct Evaluation {
    score: Score,
    best_uci: Option<String>,
    depth: Option<u32>,
}

/// A stored game as the worker needs it. `positions[k]` is the position after ply `k`.
struct Line {
    start: Option<Fen>,
    moves: Vec<UciMove>,
    positions: Vec<Position>,
}

impl Line {
    fn replay(record: &GameRecord, rows: &[MoveRow]) -> Option<Line> {
        let start = match record.start_fen.as_deref() {
            Some(text) => Some(Fen::parse(text).ok()?),
            None => None,
        };
        let mut position = start
            .as_ref()
            .map_or_else(Position::standard, Position::from_fen);
        let mut positions = vec![position.clone()];
        let mut moves = Vec::with_capacity(rows.len());
        for (ply, row) in (1_u32..).zip(rows) {
            if row.ply != ply {
                return None;
            }
            position = position.play(Move::from_uci(&row.uci).ok()?).ok()?;
            positions.push(position.clone());
            moves.push(UciMove::parse(&row.uci).ok()?);
        }
        Some(Line {
            start,
            moves,
            positions,
        })
    }
}

impl<S, F, P, A, C> Worker<S, F, P, A, C>
where
    S: WorkerStore,
    F: EngineFactory + 'static,
    F::Handle: 'static,
    P: GameContextProvider + LiveGameProvider + 'static,
    A: AnalysisUsedSink + 'static,
    C: WorkerClock,
{
    async fn run(mut self, ready: oneshot::Sender<()>) {
        self.enqueue().await;
        if ready.send(()).is_err() {
            return;
        }
        let deps = Arc::clone(&self.deps);
        let mut claim_backoff = Backoff::default();
        while !self.stopping() {
            if deps.clock.now() >= self.enqueue_not_before {
                self.enqueue().await;
            }
            if self.stopping() {
                break;
            }
            let claimed_at = deps.clock.now();
            match deps.store.claim_job(deps.owner.clone()).await {
                Ok(Some(game)) => {
                    claim_backoff = Backoff::default();
                    let lease = Lease {
                        game,
                        next_beat: claimed_at.saturating_add(HEARTBEAT_EVERY),
                    };
                    if self.run_job(lease).await == JobEnd::Left {
                        self.idle().await;
                    }
                }
                Ok(None) => {
                    claim_backoff = Backoff::default();
                    self.idle().await;
                }
                Err(error) => {
                    if is_transient(&error) {
                        tracing::warn!(%error, "analysis job claim will be retried");
                    } else {
                        tracing::error!(%error, "analysis job claim failed");
                    }
                    self.pause(claim_backoff.next_delay()).await;
                }
            }
        }
    }

    fn stopping(&self) -> bool {
        is_stopping(&self.stop)
    }

    /// Attempts the enqueue calls that have not yet succeeded.
    async fn enqueue(&mut self) {
        if self.requeue_failed_due {
            match self.deps.store.enqueue_failed_once_per_start().await {
                Ok(_) => self.requeue_failed_due = false,
                Err(error) => tracing::warn!(%error, "requeue of failed analysis jobs failed"),
            }
        }
        if self.enqueue_unevaluated_due && !self.stopping() {
            match self.deps.store.enqueue_unevaluated_games().await {
                Ok(_) => self.enqueue_unevaluated_due = false,
                Err(error) => tracing::warn!(%error, "queueing unevaluated games failed"),
            }
        }
        if self.requeue_failed_due || self.enqueue_unevaluated_due {
            self.enqueue_not_before = self
                .deps
                .clock
                .now()
                .saturating_add(self.enqueue_backoff.next_delay());
        }
    }

    /// Waits with no job held: the idle tick, a pending enqueue retry, a wake-up or `stop`.
    async fn idle(&mut self) {
        let now = self.deps.clock.now();
        let mut until = now.saturating_add(IDLE_TICK);
        if (self.requeue_failed_due || self.enqueue_unevaluated_due)
            && self.enqueue_not_before > now
        {
            until = until.min(self.enqueue_not_before);
        }
        tokio::select! {
            () = stop_signal(self.stop.clone()) => {}
            () = self.deps.wake.notified() => {}
            () = self.deps.clock.sleep_until(until) => {}
        }
    }

    /// A retry delay with no job held. Only `stop` shortens it.
    async fn pause(&mut self, delay: Duration) {
        let until = self.deps.clock.now().saturating_add(delay);
        tokio::select! {
            () = stop_signal(self.stop.clone()) => {}
            () = self.deps.clock.sleep_until(until) => {}
        }
    }

    // ---- while a job is held ----

    fn heartbeat_result(&self, result: Result<(), StoreError>) -> Result<(), Halt> {
        match result {
            Ok(()) => Ok(()),
            Err(StoreError::NotOwner | StoreError::NotFound { .. }) => Err(Halt::Lost),
            Err(error) => {
                // Tried again at the next tick, without backoff (ruling 1).
                tracing::warn!(%error, "analysis job heartbeat failed");
                Ok(())
            }
        }
    }

    /// Sends one heartbeat now, unless `stop` has been seen.
    async fn beat(&mut self, lease: &mut Lease) -> Result<(), Halt> {
        if self.stopping() {
            return Err(Halt::Stop);
        }
        let deps = Arc::clone(&self.deps);
        lease.next_beat = deps.clock.now().saturating_add(HEARTBEAT_EVERY);
        let result = deps
            .store
            .job_heartbeat(lease.game, deps.owner.clone())
            .await;
        self.heartbeat_result(result)
    }

    /// Drives cancellable work while keeping the lease. A heartbeat in flight is awaited.
    async fn hold<W: Future>(&mut self, lease: &mut Lease, work: W) -> Result<W::Output, Halt> {
        let deps = Arc::clone(&self.deps);
        let mut work = Some(Box::pin(work));
        let mut output = None;
        loop {
            if self.stopping() {
                return Err(Halt::Stop);
            }
            if let Some(output) = output.take() {
                return Ok(output);
            }
            let now = deps.clock.now();
            if now >= lease.next_beat {
                lease.next_beat = now.saturating_add(HEARTBEAT_EVERY);
                let mut beat = pin!(deps.store.job_heartbeat(lease.game, deps.owner.clone()));
                let result = loop {
                    tokio::select! {
                        biased;
                        () = stop_signal(self.stop.clone()), if work.is_some() => work = None,
                        result = &mut beat => break result,
                        value = poll_slot(&mut work), if work.is_some() => {
                            output = Some(value);
                            work = None;
                        }
                    }
                };
                self.heartbeat_result(result)?;
                continue;
            }
            tokio::select! {
                biased;
                () = stop_signal(self.stop.clone()) => return Err(Halt::Stop),
                () = deps.clock.sleep_until(lease.next_beat) => {}
                value = poll_slot(&mut work) => return Ok(value),
            }
        }
    }

    /// Keeps a started read alive if shutdown or lease loss interrupts it. Dropping a Store
    /// read would detach its blocking query and let the query outlive the worker.
    async fn hold_read<W: Future>(
        &mut self,
        lease: &mut Lease,
        read: W,
    ) -> Result<W::Output, Halt> {
        let mut read = pin!(read);
        let mut read_pending = false;
        let result = self
            .hold(
                lease,
                poll_fn(|cx| {
                    let poll = read.as_mut().poll(cx);
                    read_pending = poll.is_pending();
                    poll
                }),
            )
            .await;
        if read_pending {
            let _ = read.await;
        }
        result
    }

    /// Waits a retry delay while the heartbeat continues.
    async fn back_off(&mut self, lease: &mut Lease, backoff: &mut Backoff) -> Result<(), Halt> {
        let deps = Arc::clone(&self.deps);
        let until = deps.clock.now().saturating_add(backoff.next_delay());
        self.hold(lease, deps.clock.sleep_until(until)).await
    }

    /// A Store read, retried while the Store is busy or unavailable.
    async fn read<T, W>(
        &mut self,
        lease: &mut Lease,
        make: impl Fn() -> W + Send,
    ) -> Result<Result<T, StoreError>, Halt>
    where
        T: Send,
        W: Future<Output = Result<T, StoreError>> + Send,
    {
        let mut backoff = Backoff::default();
        loop {
            match self.hold_read(lease, make()).await? {
                Err(error) if is_transient(&error) => {
                    tracing::warn!(%error, "analysis read will be retried");
                    self.back_off(lease, &mut backoff).await?;
                }
                result => return Ok(result),
            }
        }
    }

    /// A Store write for the held job, retried while the Store is busy or unavailable. A due
    /// heartbeat goes first. Once sent, the write is awaited to its end.
    async fn write<T, W>(
        &mut self,
        lease: &mut Lease,
        make: impl Fn() -> W + Send,
    ) -> Result<Result<T, StoreError>, Halt>
    where
        T: Send,
        W: Future<Output = Result<T, StoreError>> + Send,
    {
        let mut backoff = Backoff::default();
        loop {
            if self.deps.clock.now() >= lease.next_beat {
                self.beat(lease).await?;
            }
            if self.stopping() {
                return Err(Halt::Stop);
            }
            match make().await {
                Err(error) if is_transient(&error) => {
                    tracing::warn!(%error, "analysis write will be retried");
                    self.back_off(lease, &mut backoff).await?;
                }
                result => return Ok(result),
            }
        }
    }

    async fn run_job(&mut self, mut lease: Lease) -> JobEnd {
        let deps = Arc::clone(&self.deps);
        let game = lease.game;
        let ended = match self.evaluate(&mut lease).await {
            Ok(()) => {
                self.write(&mut lease, || {
                    deps.store.complete_job(game, deps.owner.clone())
                })
                .await
            }
            Err(Fault::Failed(code)) => {
                tracing::warn!(?game, code, "analysis job failed");
                self.write(&mut lease, || deps.store.fail_job(game, deps.owner.clone()))
                    .await
            }
            Err(Fault::Halt(halt)) => Err(halt),
        };
        match ended {
            Ok(Ok(())) => JobEnd::Ended,
            Ok(Err(StoreError::NotOwner)) | Err(Halt::Lost) => {
                tracing::warn!(?game, "analysis job is no longer owned by this worker");
                JobEnd::Left
            }
            Ok(Err(error)) => {
                tracing::error!(?game, %error, "analysis job could not be ended");
                JobEnd::Left
            }
            Err(Halt::Stop) => JobEnd::Left,
        }
    }

    /// Stores a row for every ply that has none.
    async fn evaluate(&mut self, lease: &mut Lease) -> Result<(), Fault> {
        let deps = Arc::clone(&self.deps);
        let game = lease.game;
        let record = self
            .read(lease, || deps.store.get_game(game))
            .await?
            .map_err(|_| Fault::Failed("store_read"))?;
        // Never during play (DAT-3). The gateway's policy check is the second guard.
        if record.status == GameStatus::InProgress {
            return Err(Fault::Failed("game_not_finished"));
        }
        let rows = self
            .read(lease, || deps.store.game_moves(game))
            .await?
            .map_err(|_| Fault::Failed("store_read"))?;
        let stored = self
            .read(lease, || deps.store.get_game_analysis(game))
            .await?
            .map_err(|_| Fault::Failed("store_read"))?;
        let line = Line::replay(&record, &rows).ok_or(Fault::Failed("stored_moves"))?;

        // The score of the position after the previous ply, when it is known.
        let mut previous: Option<Score> = None;
        for (index, (ply, pair)) in (1_u32..).zip(line.positions.windows(2)).enumerate() {
            if let Some(row) = stored.evals.iter().find(|row| row.ply == ply) {
                previous = row.mate.map(Score::Mate).or_else(|| row.cp.map(Score::Cp));
                continue;
            }
            let [before_position, after_position] = pair else {
                return Err(Fault::Failed("stored_moves"));
            };
            let before = match previous {
                Some(score) => score,
                None => {
                    self.evaluate_position(lease, &line, index, before_position)
                        .await?
                        .score
                }
            };
            let after = self
                .evaluate_position(lease, &line, index.saturating_add(1), after_position)
                .await?;
            let engine_version = self.engine_version(lease).await?;
            let assessment = assess(before_position.turn(), before, after.score);
            let (cp, mate) = match after.score {
                Score::Cp(value) => (Some(value), None),
                Score::Mate(value) => (None, Some(value)),
            };
            let row = MoveEvalRow {
                game,
                ply,
                cp,
                mate,
                best_uci: after.best_uci,
                cp_loss: assessment.cp_loss,
                flag: assessment.flag,
                depth: after.depth,
                engine_version,
            };
            match self
                .write(lease, || deps.store.upsert_move_eval(row.clone()))
                .await?
            {
                Ok(()) => {}
                Err(StoreError::NotFound { .. }) => return Err(Halt::Lost.into()),
                Err(_) => return Err(Fault::Failed("store_write")),
            }
            self.beat(lease).await?;
            previous = Some(after.score);
        }
        Ok(())
    }

    /// The position after `plies` moves. One with no legal move is judged by `chess-rules` and
    /// never sent to the engine (C1).
    async fn evaluate_position(
        &mut self,
        lease: &mut Lease,
        line: &Line,
        plies: usize,
        position: &Position,
    ) -> Result<Evaluation, Fault> {
        if position.legal_moves().is_empty() {
            let score = if position.is_check() {
                Score::Mate(0)
            } else {
                Score::Cp(0)
            };
            return Ok(Evaluation {
                score,
                best_uci: None,
                depth: None,
            });
        }
        let moves = line
            .moves
            .get(..plies)
            .ok_or(Fault::Failed("stored_moves"))?
            .to_vec();
        let limits = SearchLimits::new(SEARCH_TIME, None, None)
            .map_err(|_| Fault::Failed("engine_internal"))?;
        let request = SearchRequest::new(
            SearchPosition::Moves {
                start: line.start.clone(),
                moves,
            },
            limits,
        );
        let deps = Arc::clone(&self.deps);
        let game = lease.game;
        let mut backoff = Backoff::default();
        loop {
            let prepare = deps
                .gateway
                .prepare_background_analysis(game, request.clone());
            let result = match self.hold_read(lease, prepare).await? {
                Ok(search) => self.hold(lease, search).await?,
                Err(error) => Err(error),
            };
            match result {
                Ok(result) => {
                    // Without an `info` line the score is a filler, and a mate in zero for a
                    // position that has moves is nonsense. Neither is stored.
                    if result.depth == 0 || result.score == Score::Mate(0) {
                        return Err(Fault::Failed("engine_no_evaluation"));
                    }
                    return Ok(Evaluation {
                        score: result.score,
                        best_uci: Some(result.best.as_str().to_owned()),
                        depth: Some(result.depth),
                    });
                }
                // An interactive request took the engine: the same position again (C4).
                Err(GatewayError::Engine(EngineError::Preempted { .. })) => {
                    tokio::task::yield_now().await;
                }
                Err(GatewayError::Context(ContextError::Transient)) => {
                    self.back_off(lease, &mut backoff).await?;
                }
                Err(error) => return Err(Fault::Failed(failure_code(&error))),
            }
        }
    }

    /// May start the engine; sends no position (ruling 2). A failure writes no row.
    async fn engine_version(&mut self, lease: &mut Lease) -> Result<String, Fault> {
        let deps = Arc::clone(&self.deps);
        self.hold(lease, deps.gateway.analysis_engine_version())
            .await?
            .map_err(|error| Fault::Failed(failure_code(&error)))
    }
}

/// A code for the diagnostic log: no path, position or engine text (NFR-10).
fn failure_code(error: &GatewayError) -> &'static str {
    match error {
        GatewayError::Engine(error) => match error.class() {
            ErrorClass::Unavailable(cause) => cause,
            ErrorClass::NotAFailure | ErrorClass::Internal => "engine_internal",
        },
        GatewayError::Context(_) => "context_unavailable",
        GatewayError::Denied(_) => "policy_denied",
        GatewayError::Session(_) => "session",
    }
}

#[cfg(test)]
#[cfg(feature = "test-support")]
mod tests;
