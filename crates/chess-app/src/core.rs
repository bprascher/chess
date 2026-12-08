//! DD-APP-01 life cycle: start-up (SEQ-APP-07), recovery mode and shutdown (IFP-APP-05, SDD
//! 11.9 C5 to C7).
//!
//! Core's public startup, state and shutdown facade plus its crate-private life-cycle implementation.
//!
//! Rules that shape the code:
//! - `Ready` is published only after the worker's readiness acknowledgement, also after a
//!   recovery command.
//! - Shutdown and recovery run on their own tasks: a caller that gives up cannot leave them
//!   half done. In particular `WorkerHandle::stop` is never dropped (FIND-AW-04).
//! - The Store is released only after the worker has been joined, every session actor has
//!   ended and the engine pool has shut down.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
#[cfg(feature = "test-support")]
use std::sync::Mutex as StdMutex;
#[cfg(feature = "test-support")]
use std::sync::atomic::{AtomicI64, AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use chess_domain::{MonoMs, RosterError, RosterGen, RosterSeed, TimeSource, WallMs};
#[cfg(feature = "test-support")]
use chess_domain::{Rng, SplitMix64};
#[cfg(feature = "test-support")]
use chess_engine::FakeEngine;
use chess_engine::{
    BinaryLocator, EngineConfig, EngineError, EnginePool, PINNED_UCI_ELO_RANGE, ProcessSpawner,
};
use chess_store::{
    NewComputer, OpenedStore, PROCESS_HEARTBEAT_EVERY, RestoreReport, SetAside, Store, StoreError,
    StoreOptions,
};
use thiserror::Error;
use tokio::sync::{Mutex, OwnedRwLockReadGuard, RwLock, watch};
use tokio::task::JoinHandle;

use crate::analysis::worker::{
    self, StopReport, TokioClock, WorkerClock, WorkerHandle, WorkerStore,
};
use crate::convert::uci_range_from_engine;
use crate::diag::{DiagEvent, DiagnosticLog, Level, ProcessKind};
use crate::gateway::{EngineFactory, EngineGateway};
use crate::recovery::{CoreRecovery, RecoveryError, RecoveryProblem};
use crate::seams::EngineShutdownHandle;
use crate::session::SessionRegistry;

/// The public Core facade.
pub struct Core {
    lifecycle: Lifecycle<ProductionHost>,
}

struct ProductionHost {
    config: CoreConfig,
    time: Arc<dyn TimeSource>,
    #[cfg(feature = "test-support")]
    fake_engine: Option<Arc<FakeEngine>>,
    #[cfg(feature = "test-support")]
    rng: Option<StdMutex<SplitMix64>>,
}

impl ProductionHost {
    fn new(config: CoreConfig) -> Self {
        Self {
            config,
            time: Arc::new(SystemTimeSource::new()),
            #[cfg(feature = "test-support")]
            fake_engine: None,
            #[cfg(feature = "test-support")]
            rng: None,
        }
    }

    #[cfg(feature = "test-support")]
    fn for_test(config: CoreConfig, clock: Arc<ManualClock>, rng_seed: u64) -> Self {
        Self {
            config,
            time: clock,
            fake_engine: Some(Arc::new(FakeEngine::first_legal())),
            rng: Some(StdMutex::new(SplitMix64::new(rng_seed))),
        }
    }
}

struct SystemTimeSource {
    origin: Instant,
}

impl SystemTimeSource {
    fn new() -> Self {
        Self {
            origin: Instant::now(),
        }
    }
}

impl TimeSource for SystemTimeSource {
    fn mono(&self) -> MonoMs {
        MonoMs(u64::try_from(self.origin.elapsed().as_millis()).unwrap_or(u64::MAX))
    }

    fn wall(&self) -> WallMs {
        let elapsed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        WallMs(i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX))
    }
}

impl Host for ProductionHost {
    type Engine = CoreEngine;
    type WorkerStore = Store;
    type Clock = TokioClock;

    fn store_options(&self) -> StoreOptions {
        StoreOptions::new(chess_store::DataDir::new(self.config.data_dir.path.clone()))
            .with_process(
                self.config.front_end.store_kind(),
                &self.config.build_version,
            )
    }

    fn time(&self) -> Arc<dyn TimeSource> {
        self.time.clone()
    }

    fn roster_seed(&self) -> Result<RosterSeed, LifecycleError> {
        #[cfg(feature = "test-support")]
        if let Some(rng) = &self.rng {
            let mut rng = rng
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            return Ok(RosterSeed::new(rng.next_u64() as u32));
        }
        let mut bytes = [0_u8; 4];
        getrandom::fill(&mut bytes).map_err(|_| LifecycleError::Random)?;
        Ok(RosterSeed::new(u32::from_le_bytes(bytes)))
    }

    fn engine(&self) -> Result<Self::Engine, LifecycleError> {
        #[cfg(feature = "test-support")]
        if let Some(engine) = &self.fake_engine {
            return Ok(CoreEngine::Fake(Arc::clone(engine)));
        }
        let located = BinaryLocator::from_environment()?.locate()?;
        Ok(EnginePool::new(
            EngineConfig::default(),
            located,
            Arc::new(ProcessSpawner::new()),
        )?
        .into())
    }

    fn worker_store(&self, store: Store) -> Arc<Self::WorkerStore> {
        Arc::new(store)
    }

    fn worker_clock(&self) -> Arc<Self::Clock> {
        Arc::new(TokioClock::new())
    }
}

#[derive(Clone)]
enum CoreEngine {
    Real(EnginePool),
    #[cfg(feature = "test-support")]
    Fake(Arc<FakeEngine>),
}

impl From<EnginePool> for CoreEngine {
    fn from(pool: EnginePool) -> Self {
        Self::Real(pool)
    }
}

impl EngineFactory for CoreEngine {
    fn computer_side(
        &self,
        game_id: chess_domain::GameId,
        side: chess_rules::Side,
        personality: chess_engine::EnginePersonality,
    ) -> Result<crate::seams::AppEngine, EngineError> {
        match self {
            Self::Real(pool) => EngineFactory::computer_side(pool, game_id, side, personality),
            #[cfg(feature = "test-support")]
            Self::Fake(engine) => Ok(crate::seams::AppEngine::Fake(Arc::clone(engine))),
        }
    }

    fn analysis(
        &self,
        priority: chess_engine::AnalysisPriority,
    ) -> Result<crate::seams::AppEngine, EngineError> {
        match self {
            Self::Real(pool) => EngineFactory::analysis(pool, priority),
            #[cfg(feature = "test-support")]
            Self::Fake(engine) => Ok(crate::seams::AppEngine::Fake(Arc::clone(engine))),
        }
    }

    fn shutdown_handle(&self) -> EngineShutdownHandle {
        match self {
            Self::Real(pool) => EngineFactory::shutdown_handle(pool),
            #[cfg(feature = "test-support")]
            Self::Fake(_) => EngineShutdownHandle::new(async {}),
        }
    }
}

impl Core {
    /// Opens the resolved Store, enters recovery mode for a missing or corrupt Store, or returns
    /// a typed startup error. `Ready` is published only after the worker readiness handshake.
    pub async fn open_default(config: CoreConfig) -> Result<Self, OpenError> {
        let host = ProductionHost::new(config);
        Self::open_host(host).await
    }

    async fn open_host(host: ProductionHost) -> Result<Self, OpenError> {
        let lifecycle = Lifecycle::open_with_diagnostic(host)
            .await
            .map_err(|(error, id)| map_lifecycle_error(error, id))?;
        Ok(Self { lifecycle })
    }

    #[cfg(feature = "test-support")]
    async fn open_test(
        config: CoreConfig,
        clock: Arc<ManualClock>,
        rng_seed: u64,
    ) -> Result<Self, OpenError> {
        Self::open_host(ProductionHost::for_test(config, clock, rng_seed)).await
    }

    /// Reports the public lifecycle state.
    pub fn state(&self) -> CoreState {
        state_from_phase(self.lifecycle.phase())
    }

    /// Closes command admission, suspends live sessions, joins background work, and releases
    /// the Store after factory-owned engine shutdown completes. Repeated calls return the same
    /// completed result; dropping the caller's future does not cancel the shutdown.
    pub async fn shutdown(&self, deadline: Duration) {
        let _ = self.lifecycle.shutdown(deadline).await;
    }
}

#[cfg(feature = "test-support")]
struct ManualClock {
    mono_ms: AtomicU64,
    wall_ms: AtomicI64,
}

#[cfg(feature = "test-support")]
impl TimeSource for ManualClock {
    fn mono(&self) -> MonoMs {
        MonoMs(self.mono_ms.load(Ordering::SeqCst))
    }

    fn wall(&self) -> WallMs {
        WallMs(self.wall_ms.load(Ordering::SeqCst))
    }
}

#[cfg(feature = "test-support")]
struct TemporaryDirectory(PathBuf);

#[cfg(feature = "test-support")]
impl TemporaryDirectory {
    fn new() -> Self {
        static NEXT_ID: AtomicU64 = AtomicU64::new(1);
        let parent = std::env::temp_dir();
        loop {
            let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
            let path = parent.join(format!("chess-app-test-{}-{id}", std::process::id()));
            match std::fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("could not create isolated test data directory: {error}"),
            }
        }
    }
}

#[cfg(feature = "test-support")]
impl Drop for TemporaryDirectory {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Builds a Core with private fake engine, clock, RNG and Store fault controls.
#[cfg(feature = "test-support")]
pub struct TestCoreBuilder {
    data_dir: Option<PathBuf>,
    temporary: Option<TemporaryDirectory>,
    fault_plan: Option<crate::test_support::FaultPlan>,
    mono_ms: u64,
    wall_ms: i64,
    rng_seed: u64,
}

#[cfg(feature = "test-support")]
impl TestCoreBuilder {
    /// Creates a builder with a new isolated temporary Store directory.
    pub fn new() -> Self {
        Self {
            data_dir: None,
            temporary: Some(TemporaryDirectory::new()),
            fault_plan: None,
            mono_ms: 0,
            wall_ms: 0,
            rng_seed: 0,
        }
    }

    /// Uses a caller-owned Store directory instead of the isolated temporary directory.
    pub fn with_data_dir(mut self, path: PathBuf) -> Self {
        self.temporary = None;
        self.data_dir = Some(path);
        self
    }

    /// Installs a Store fault plan for this Core's data directory.
    pub fn with_fault_plan(mut self, plan: crate::test_support::FaultPlan) -> Self {
        self.fault_plan = Some(plan);
        self
    }

    /// Sets the starting monotonic and wall clock values in milliseconds.
    pub fn with_clock(mut self, mono_ms: u64, wall_ms: i64) -> Self {
        self.mono_ms = mono_ms;
        self.wall_ms = wall_ms;
        self
    }

    /// Sets the deterministic seed used by the Core's test RNG.
    pub fn with_rng_seed(mut self, seed: u64) -> Self {
        self.rng_seed = seed;
        self
    }

    /// Builds the opaque test Core using `cfg` for front-end and build metadata.
    pub async fn build(mut self, mut cfg: CoreConfig) -> Result<TestCore, OpenError> {
        let (path, temporary) = match self.data_dir.take() {
            Some(path) => (path, None),
            None => {
                let temporary = self
                    .temporary
                    .take()
                    .unwrap_or_else(TemporaryDirectory::new);
                (temporary.0.clone(), Some(temporary))
            }
        };
        cfg.data_dir.path = path.clone();
        cfg.data_dir.source = DataDirSource::Flag;
        let fault_guard = self
            .fault_plan
            .take()
            .map(|plan| {
                plan.install(&path).map_err(|_| {
                    let diagnostic = DiagnosticLog::open(&path, cfg.front_end.store_kind());
                    let id = diagnostic.correlation_id();
                    diagnostic.event(
                        Level::Error,
                        DiagEvent::StartupFailed {
                            id,
                            code: "test_fault_install_failed",
                        },
                    );
                    OpenError::Internal { id }
                })
            })
            .transpose()?;
        let clock = Arc::new(ManualClock {
            mono_ms: AtomicU64::new(self.mono_ms),
            wall_ms: AtomicI64::new(self.wall_ms),
        });
        let core = Core::open_test(cfg, Arc::clone(&clock), self.rng_seed).await?;
        Ok(TestCore {
            core,
            clock,
            _fault_guard: fault_guard,
            _temporary: temporary,
        })
    }
}

/// Opaque owner for a Core built with test-only controls.
#[cfg(feature = "test-support")]
pub struct TestCore {
    core: Core,
    clock: Arc<ManualClock>,
    // The guard is dropped before the temporary directory is removed.
    _fault_guard: Option<chess_store::fault::FaultGuard>,
    _temporary: Option<TemporaryDirectory>,
}

#[cfg(feature = "test-support")]
impl TestCore {
    /// Borrows the Core through its normal public API.
    pub fn core(&self) -> &Core {
        &self.core
    }

    /// Advances both clocks by the supplied millisecond deltas.
    pub fn advance_clock(&self, mono_delta_ms: u64, wall_delta_ms: i64) {
        saturating_add_u64(&self.clock.mono_ms, mono_delta_ms);
        saturating_add_i64(&self.clock.wall_ms, wall_delta_ms);
    }
}

#[cfg(feature = "test-support")]
fn saturating_add_u64(value: &AtomicU64, delta: u64) {
    let mut current = value.load(Ordering::SeqCst);
    loop {
        let next = current.saturating_add(delta);
        match value.compare_exchange_weak(current, next, Ordering::SeqCst, Ordering::SeqCst) {
            Ok(_) => return,
            Err(actual) => current = actual,
        }
    }
}

#[cfg(feature = "test-support")]
fn saturating_add_i64(value: &AtomicI64, delta: i64) {
    let mut current = value.load(Ordering::SeqCst);
    loop {
        let next = current.saturating_add(delta);
        match value.compare_exchange_weak(current, next, Ordering::SeqCst, Ordering::SeqCst) {
            Ok(_) => return,
            Err(actual) => current = actual,
        }
    }
}

/// The front-end that owns the Core process registration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrontEndKind {
    Cli,
    Server,
    Desktop,
}

impl FrontEndKind {
    pub(crate) const fn store_kind(self) -> &'static str {
        match self {
            Self::Cli => "cli",
            Self::Server => "server",
            Self::Desktop => "desktop",
        }
    }
}

/// The origin used to resolve the data directory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataDirSource {
    Flag,
    Env,
    Default,
}

/// A resolved data directory without exposing the Store crate's `DataDir` wrapper.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataDirChoice {
    pub path: PathBuf,
    pub source: DataDirSource,
}

/// Settings shared by the production and test Core entry points.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoreConfig {
    pub data_dir: DataDirChoice,
    pub build_version: String,
    pub front_end: FrontEndKind,
}

/// Core startup and lifecycle state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoreState {
    Ready,
    NeedsRecovery(StoreProblem),
    Closed,
}

/// Why an existing store requires user recovery.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoreProblem {
    Missing,
    Corrupt,
}

impl From<RecoveryProblem> for StoreProblem {
    fn from(problem: RecoveryProblem) -> Self {
        match problem {
            RecoveryProblem::StoreMissing => Self::Missing,
            RecoveryProblem::StoreCorrupt => Self::Corrupt,
        }
    }
}

/// Stable, opaque correlation key used by diagnostic records and startup errors.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct CorrelationId(u64);

impl CorrelationId {
    pub(crate) const fn new(value: u64) -> Self {
        Self(value)
    }
}

impl std::fmt::Display for CorrelationId {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(formatter)
    }
}

impl std::fmt::Debug for CorrelationId {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("CorrelationId(<opaque>)")
    }
}

/// App-owned categories for Store failures, with no path or lower-crate error value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum StoreUnavailableCause {
    #[error("disk full")]
    DiskFull,
    #[error("read only")]
    ReadOnly,
    #[error("permission denied")]
    Permission,
    #[error("I/O error")]
    Io(std::io::ErrorKind),
    #[error("store busy")]
    Busy,
    #[error("store in use")]
    InUse,
    #[error("durability unsupported")]
    DurabilityUnsupported { errno: i32 },
}

/// App-owned categories for failures while making a pre-upgrade backup.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum BackupFailureCause {
    #[error("backup target already exists")]
    TargetExists,
    #[error("backup I/O error")]
    Io(std::io::ErrorKind),
    #[error("backup copy failed")]
    CopyFailed,
    #[error("backup verification failed")]
    VerifyFailed,
}

/// A blocking reason that prevents opening the current store.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum BlockReason {
    #[error("store schema {db_version} is newer than application schema {app_version}")]
    SchemaTooNew { db_version: u32, app_version: u32 },
    #[error("another version is running: {version} ({kind})")]
    OtherVersionRunning { version: String, kind: String },
    #[error("pre-upgrade backup failed: {cause}")]
    BackupFailed { cause: BackupFailureCause },
}

/// A failure that prevents Core startup.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum OpenError {
    #[error("Core startup is blocked: {0}")]
    Blocked(BlockReason),
    #[error("the store is unavailable: {cause}")]
    StoreUnavailable { cause: StoreUnavailableCause },
    #[error("internal startup failure (diagnostic id {id})")]
    Internal { id: CorrelationId },
}

/// Failure to determine a data directory from the flag or environment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ConfigError {
    #[error("no data directory was provided and no default could be resolved")]
    NoDataDir,
}

/// Version information for front-end diagnostics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildInfo {
    pub build_version: String,
    pub protocol_version: u32,
}

/// Resolve `--data-dir`, `CHESS_DATA_DIR`, then `HOME` through the Store-owned resolver.
pub fn resolve_data_dir(
    flag: Option<&Path>,
    env: &dyn Fn(&str) -> Option<String>,
) -> Result<DataDirChoice, ConfigError> {
    let env_dir = env("CHESS_DATA_DIR");
    let home = env("HOME");
    let source = if flag.is_some_and(|path| !path.as_os_str().is_empty()) {
        DataDirSource::Flag
    } else if env_dir.as_deref().is_some_and(|value| !value.is_empty()) {
        DataDirSource::Env
    } else if home.as_deref().is_some_and(|value| !value.is_empty()) {
        DataDirSource::Default
    } else {
        return Err(ConfigError::NoDataDir);
    };
    let resolved = chess_store::DataDir::resolve(
        flag,
        env_dir.as_deref().map(OsStr::new),
        home.as_deref().map(Path::new),
    )
    .ok_or(ConfigError::NoDataDir)?;
    Ok(DataDirChoice {
        path: resolved.root().to_path_buf(),
        source,
    })
}

/// Create a fresh UUIDv4 for CLI-originated games.
///
/// # Panics
///
/// Panics if the operating system random source fails. The approved public signature has no
/// error result; returning an identifier without OS-provided random bytes would violate its
/// UUIDv4 source contract.
pub fn new_game_uuid() -> chess_domain::GameId {
    let mut bytes = [0_u8; 16];
    getrandom::fill(&mut bytes).expect("operating system random source unavailable");
    chess_domain::GameId::from_uuid(uuid::Builder::from_random_bytes(bytes).into_uuid())
}

/// Convert Store open failures to the public startup taxonomy.
/// `None` represents Missing or Corrupt, which require a recovery-mode Core instead of an error.
pub(crate) fn map_store_open_error(error: StoreError, id: CorrelationId) -> Option<OpenError> {
    let result = match error {
        StoreError::Missing | StoreError::Corrupt => return None,
        StoreError::SchemaTooNew { db, app } => OpenError::Blocked(BlockReason::SchemaTooNew {
            db_version: db,
            app_version: app,
        }),
        StoreError::BackupFailed { cause } => OpenError::Blocked(BlockReason::BackupFailed {
            cause: cause.into(),
        }),
        StoreError::OtherVersionRunning { version, kind } => {
            OpenError::Blocked(BlockReason::OtherVersionRunning { version, kind })
        }
        StoreError::Unavailable { cause } => OpenError::StoreUnavailable {
            cause: cause.into(),
        },
        StoreError::Busy => OpenError::StoreUnavailable {
            cause: StoreUnavailableCause::Busy,
        },
        StoreError::Exclusive { .. } => OpenError::StoreUnavailable {
            cause: StoreUnavailableCause::InUse,
        },
        StoreError::DurabilityUnsupported { errno, .. } => OpenError::StoreUnavailable {
            cause: StoreUnavailableCause::DurabilityUnsupported { errno },
        },
        _ => OpenError::Internal { id },
    };
    Some(result)
}

impl From<chess_store::UnavailableCause> for StoreUnavailableCause {
    fn from(cause: chess_store::UnavailableCause) -> Self {
        match cause {
            chess_store::UnavailableCause::DiskFull => Self::DiskFull,
            chess_store::UnavailableCause::ReadOnly => Self::ReadOnly,
            chess_store::UnavailableCause::Permission => Self::Permission,
            chess_store::UnavailableCause::Io(kind) => Self::Io(kind),
        }
    }
}

impl From<chess_store::BackupCause> for BackupFailureCause {
    fn from(cause: chess_store::BackupCause) -> Self {
        match cause {
            chess_store::BackupCause::TargetExists => Self::TargetExists,
            chess_store::BackupCause::Io(kind) => Self::Io(kind),
            chess_store::BackupCause::CopyFailed => Self::CopyFailed,
            chess_store::BackupCause::VerifyFailed => Self::VerifyFailed,
        }
    }
}

/// The edges of the life cycle. Building any of them must not contact the engine (C6).
pub(crate) trait Host: Send + Sync + 'static {
    type Engine: EngineFactory + Clone + Send + Sync + 'static;
    type WorkerStore: WorkerStore;
    type Clock: WorkerClock;

    fn store_options(&self) -> StoreOptions;
    fn time(&self) -> Arc<dyn TimeSource>;
    /// The seed of the first-launch roster, from the random source.
    fn roster_seed(&self) -> Result<RosterSeed, LifecycleError>;
    fn engine(&self) -> Result<Self::Engine, LifecycleError>;
    fn worker_store(&self, store: Store) -> Arc<Self::WorkerStore>;
    fn worker_clock(&self) -> Arc<Self::Clock>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Phase {
    NeedsRecovery(RecoveryProblem),
    Ready,
    ShuttingDown,
    Closed,
}

/// The commands the life cycle tells apart (DD-APP-01).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CommandClass {
    Ordinary,
    CreateFreshStore,
    RestoreBackup,
    PreviewDataImport,
    ApplyDataImport,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub(crate) enum Refused {
    /// Recovery mode: the command gets the stored problem.
    #[error("the store needs recovery")]
    NeedsRecovery(RecoveryProblem),
    #[error("the core is shutting down")]
    Closing,
    #[error("the core is closed")]
    Closed,
    /// A recovery command on a usable store.
    #[error("the store does not need recovery")]
    NotInRecovery,
}

#[derive(Debug, Error)]
pub(crate) enum LifecycleError {
    #[error(transparent)]
    Refused(#[from] Refused),
    #[error(transparent)]
    Store(#[from] StoreError),
    #[error(transparent)]
    Confirmation(#[from] RecoveryError),
    #[error("the first-launch roster could not be generated")]
    Roster(#[from] RosterError),
    #[error("the engine factory could not be prepared")]
    Engine(#[from] EngineError),
    #[error("the operating system random source failed")]
    Random,
    #[error(transparent)]
    Worker(#[from] worker::WorkerStartError),
    #[error("a life-cycle task failed")]
    Task,
}

pub(crate) fn map_lifecycle_error(error: LifecycleError, id: CorrelationId) -> OpenError {
    match error {
        LifecycleError::Store(error) => {
            map_store_open_error(error, id).unwrap_or(OpenError::Internal { id })
        }
        LifecycleError::Refused(_)
        | LifecycleError::Confirmation(_)
        | LifecycleError::Roster(_)
        | LifecycleError::Engine(_)
        | LifecycleError::Random
        | LifecycleError::Worker(_)
        | LifecycleError::Task => OpenError::Internal { id },
    }
}

pub(crate) const fn state_from_phase(phase: Phase) -> CoreState {
    match phase {
        Phase::NeedsRecovery(RecoveryProblem::StoreMissing) => {
            CoreState::NeedsRecovery(StoreProblem::Missing)
        }
        Phase::NeedsRecovery(RecoveryProblem::StoreCorrupt) => {
            CoreState::NeedsRecovery(StoreProblem::Corrupt)
        }
        Phase::Ready => CoreState::Ready,
        Phase::ShuttingDown | Phase::Closed => CoreState::Closed,
    }
}

fn permits(phase: Phase, class: CommandClass) -> Result<(), Refused> {
    match (phase, class) {
        (Phase::ShuttingDown, _) => Err(Refused::Closing),
        (Phase::Closed, _) => Err(Refused::Closed),
        (Phase::Ready, CommandClass::CreateFreshStore | CommandClass::RestoreBackup) => {
            Err(Refused::NotInRecovery)
        }
        (Phase::Ready, _) => Ok(()),
        (Phase::NeedsRecovery(problem), CommandClass::Ordinary) => {
            Err(Refused::NeedsRecovery(problem))
        }
        (Phase::NeedsRecovery(_), _) => Ok(()),
    }
}

/// Held while a command runs. Shutdown waits for every admission to be dropped.
pub(crate) struct Admission {
    _open: OwnedRwLockReadGuard<()>,
}

/// The registry can be borrowed while this command is admitted. The registry reference is
/// released before the admission so shutdown can drop the last Store handle.
pub(crate) struct SessionAdmission {
    registry: Arc<SessionRegistry>,
    _admission: Admission,
}

impl SessionAdmission {
    pub(crate) fn registry(&self) -> &SessionRegistry {
        &self.registry
    }
}

struct Running<H: Host> {
    sessions: Arc<SessionRegistry>,
    worker: WorkerHandle,
    engine: H::Engine,
    heartbeat: Heartbeat,
    store: Store,
}

/// The `PROCESS_HEARTBEAT` task (DD-APP-01, **Data**).
struct Heartbeat {
    stop: watch::Sender<bool>,
    task: JoinHandle<()>,
}

impl Heartbeat {
    fn start(store: Store) -> Self {
        let (stop, mut stopped) = watch::channel(false);
        let task = tokio::spawn(async move {
            loop {
                tokio::select! {
                    _ = stopped.changed() => return,
                    () = tokio::time::sleep(PROCESS_HEARTBEAT_EVERY) => {}
                }
                // Outside the select: a write that has been sent is awaited.
                if let Err(error) = store.process_heartbeat().await {
                    tracing::warn!(?error, "process heartbeat failed");
                }
            }
        });
        Self { stop, task }
    }

    /// Stops and joins the heartbeat, returning whether its task failed.
    async fn stop(self) -> bool {
        self.stop.send_replace(true);
        let failed = self.task.await.is_err();
        if failed {
            tracing::error!("the process heartbeat task failed");
        }
        failed
    }
}

enum Parts<H: Host> {
    Recovery(CoreRecovery),
    Running(Box<Running<H>>),
    Gone,
}

struct Inner<H: Host> {
    host: H,
    parts: Mutex<Parts<H>>,
    shutdown_report: OnceLock<ShutdownReport>,
    _diagnostic: DiagnosticLog,
}

/// What shutdown observed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct ShutdownReport {
    /// `None` when no worker was running.
    pub(crate) worker: Option<StopReport>,
    /// A session could not be suspended; its next resume recovers it from the journal.
    pub(crate) suspend_failed: bool,
    /// A shutdown, engine pool, or heartbeat task failed.
    pub(crate) task_failed: bool,
}

pub(crate) struct Lifecycle<H: Host> {
    phase: Arc<watch::Sender<Phase>>,
    admission: Arc<RwLock<()>>,
    inner: Arc<Inner<H>>,
}

impl<H: Host> Lifecycle<H> {
    /// SEQ-APP-07. `Missing` and `Corrupt` give a core in recovery mode; every other failure
    /// gives no core.
    pub(crate) async fn open(host: H) -> Result<Self, LifecycleError> {
        Self::open_with_diagnostic(host)
            .await
            .map_err(|(error, _)| error)
    }

    async fn open_with_diagnostic(host: H) -> Result<Self, (LifecycleError, CorrelationId)> {
        let options = host.store_options();
        let process_kind = ProcessKind::from_store_value(&options.process.kind);
        let diagnostic = DiagnosticLog::open(options.data_dir.root(), &options.process.kind);
        diagnostic.event(
            Level::Info,
            DiagEvent::StartupStarted {
                process: process_kind,
            },
        );
        let data_dir = options.data_dir.clone();
        let (phase, parts) = match Store::open(options).await {
            Ok(opened) => match start(&host, opened).await {
                Ok(running) => {
                    diagnostic.event(
                        Level::Info,
                        DiagEvent::StartupReady {
                            process: process_kind,
                        },
                    );
                    (Phase::Ready, Parts::Running(Box::new(running)))
                }
                Err(error) => {
                    let id = diagnostic.correlation_id();
                    diagnostic.event(
                        Level::Error,
                        DiagEvent::StartupFailed {
                            id,
                            code: "core_start_failed",
                        },
                    );
                    return Err((error, id));
                }
            },
            Err(error) => match CoreRecovery::from_store_error(data_dir, &error) {
                Some(recovery) => {
                    let crate::recovery::RecoveryState::NeedsRecovery(problem) = recovery.state();
                    diagnostic.event(
                        Level::Warn,
                        DiagEvent::StartupRecovery {
                            process: process_kind,
                            store_problem: match problem {
                                RecoveryProblem::StoreMissing => "store_missing",
                                RecoveryProblem::StoreCorrupt => "store_corrupt",
                            },
                        },
                    );
                    (Phase::NeedsRecovery(problem), Parts::Recovery(recovery))
                }
                None => {
                    let id = diagnostic.correlation_id();
                    diagnostic.event(
                        Level::Error,
                        DiagEvent::StartupFailed {
                            id,
                            code: crate::diag::store_open_code(&error),
                        },
                    );
                    return Err((error.into(), id));
                }
            },
        };
        Ok(Self {
            phase: Arc::new(watch::Sender::new(phase)),
            admission: Arc::default(),
            inner: Arc::new(Inner {
                host,
                parts: Mutex::new(parts),
                shutdown_report: OnceLock::new(),
                _diagnostic: diagnostic,
            }),
        })
    }

    pub(crate) fn phase(&self) -> Phase {
        *self.phase.borrow()
    }

    /// Phase changes. `ShuttingDown` is what the dispatcher turns into `ServerStopping`.
    pub(crate) fn watch_phase(&self) -> watch::Receiver<Phase> {
        self.phase.subscribe()
    }

    pub(crate) async fn admit(&self, class: CommandClass) -> Result<Admission, Refused> {
        permits(self.phase(), class)?;
        let open = Arc::clone(&self.admission).read_owned().await;
        permits(self.phase(), class)?;
        Ok(Admission { _open: open })
    }

    /// Admit an ordinary command that needs the live session registry.
    pub(crate) async fn admit_sessions(&self) -> Result<SessionAdmission, Refused> {
        let admission = self.admit(CommandClass::Ordinary).await?;
        match &*self.inner.parts.lock().await {
            Parts::Running(running) => Ok(SessionAdmission {
                registry: Arc::clone(&running.sessions),
                _admission: admission,
            }),
            Parts::Recovery(recovery) => {
                let crate::recovery::RecoveryState::NeedsRecovery(problem) = recovery.state();
                Err(Refused::NeedsRecovery(problem))
            }
            Parts::Gone => Err(Refused::Closing),
        }
    }

    /// A job was queued outside a session (an import): tell the worker.
    pub(crate) async fn job_queued(&self, _admitted: &Admission) {
        if let Parts::Running(running) = &*self.inner.parts.lock().await {
            running.worker.wake();
        }
    }

    /// `CreateFreshStore` (D-119). Returns what was set aside.
    pub(crate) async fn create_fresh_store(&self) -> Result<SetAside, LifecycleError> {
        let admitted = self.admit(CommandClass::CreateFreshStore).await?;
        let (inner, phase) = (Arc::clone(&self.inner), Arc::clone(&self.phase));
        run_to_end(async move {
            let _admitted = admitted;
            let mut parts = inner.parts.lock().await;
            let Parts::Recovery(_) = &*parts else {
                return Err(Refused::NotInRecovery.into());
            };
            let (opened, set_aside) = Store::create_fresh(inner.host.store_options()).await?;
            inner._diagnostic.event(
                Level::Info,
                DiagEvent::RecoverySucceeded {
                    operation: "create_fresh_store",
                    set_aside_entries: u64::try_from(set_aside.moved.len()).unwrap_or(u64::MAX),
                    games_created: 0,
                    games_replayed: 0,
                    games_finalised: 0,
                    games_skipped: 0,
                    moves_recovered: 0,
                    unrestored_journals: 0,
                },
            );
            match start(&inner.host, opened).await {
                Ok(running) => {
                    *parts = Parts::Running(Box::new(running));
                    publish_ready(&phase);
                    Ok(set_aside)
                }
                Err(error) => {
                    *parts = Parts::Gone;
                    phase.send_replace(Phase::Closed);
                    Err(error)
                }
            }
        })
        .await
    }

    /// `RestoreBackup{confirmed}`.
    pub(crate) async fn restore_backup(
        &self,
        confirmed: bool,
        backup: PathBuf,
    ) -> Result<RestoreReport, LifecycleError> {
        let admitted = self.admit(CommandClass::RestoreBackup).await?;
        let confirmed = CoreRecovery::confirm_restore(confirmed)?;
        let (inner, phase) = (Arc::clone(&self.inner), Arc::clone(&self.phase));
        run_to_end(async move {
            let _admitted = admitted;
            let mut parts = inner.parts.lock().await;
            let Parts::Recovery(recovery) = &*parts else {
                return Err(Refused::NotInRecovery.into());
            };
            let (report, opened) = recovery
                .restore_and_open_store(confirmed, backup, inner.host.store_options())
                .await?;
            let count = |value: usize| u64::try_from(value).unwrap_or(u64::MAX);
            inner._diagnostic.event(
                Level::Info,
                DiagEvent::RecoverySucceeded {
                    operation: "restore_backup",
                    set_aside_entries: u64::from(report.aside.is_some()),
                    games_created: count(report.games_created.len()),
                    games_replayed: count(report.games_replayed.len()),
                    games_finalised: count(report.games_finalised.len()),
                    games_skipped: count(report.games_skipped.len()),
                    moves_recovered: report.moves_recovered,
                    unrestored_journals: count(report.unrestored.len()),
                },
            );
            match start(&inner.host, opened).await {
                Ok(running) => {
                    *parts = Parts::Running(Box::new(running));
                    publish_ready(&phase);
                    Ok(report)
                }
                Err(error) => {
                    *parts = Parts::Gone;
                    phase.send_replace(Phase::Closed);
                    Err(error)
                }
            }
        })
        .await
    }

    /// IFP-APP-05. Idempotent: a second call returns when the first has finished. Dropping the
    /// returned future does not stop the shutdown.
    pub(crate) async fn shutdown(&self, deadline: Duration) -> ShutdownReport {
        let deadline = tokio::time::Instant::now() + deadline;
        // Admission closes here, before anything is awaited.
        let first = self.phase.send_if_modified(|phase| {
            let first = !matches!(phase, Phase::ShuttingDown | Phase::Closed);
            if first {
                *phase = Phase::ShuttingDown;
            }
            first
        });
        if first {
            let (inner, phase) = (Arc::clone(&self.inner), Arc::clone(&self.phase));
            let admission = Arc::clone(&self.admission);
            tokio::spawn(async move {
                let task = tokio::spawn(shutdown_parts(Arc::clone(&inner), admission, deadline));
                let report = task.await.unwrap_or_else(|_| {
                    tracing::error!("the shutdown task failed");
                    ShutdownReport {
                        task_failed: true,
                        ..ShutdownReport::default()
                    }
                });
                // Every caller observes the same report, including callers that arrive after
                // the first one has left. Publish it before announcing completion.
                let _ = inner.shutdown_report.set(report);
                phase.send_replace(Phase::Closed);
            });
        }
        let _ = self
            .watch_phase()
            .wait_for(|phase| *phase == Phase::Closed)
            .await;
        self.inner
            .shutdown_report
            .get()
            .copied()
            .unwrap_or(ShutdownReport {
                task_failed: true,
                ..ShutdownReport::default()
            })
    }
}

async fn shutdown_parts<H: Host>(
    inner: Arc<Inner<H>>,
    admission: Arc<RwLock<()>>,
    deadline: tokio::time::Instant,
) -> ShutdownReport {
    // No new claims while the admitted commands drain (IFP-APP-05). An admitted command may
    // need the parts lock, so release it before waiting for admission.
    if let Parts::Running(running) = &*inner.parts.lock().await {
        running.worker.request_stop();
    }
    let _closed = admission.write_owned().await;
    let mut parts = inner.parts.lock().await;
    match std::mem::replace(&mut *parts, Parts::Gone) {
        Parts::Running(running) => stop(*running, deadline).await,
        Parts::Recovery(_) | Parts::Gone => ShutdownReport::default(),
    }
}

/// Only a core still in recovery mode becomes `Ready`; a shutdown that has begun stays.
fn publish_ready(phase: &watch::Sender<Phase>) {
    phase.send_if_modified(|phase| {
        let recovering = matches!(phase, Phase::NeedsRecovery(_));
        if recovering {
            *phase = Phase::Ready;
        }
        recovering
    });
}

/// Runs a recovery command on its own task, so that a caller that gives up cannot cut it.
async fn run_to_end<T: Send + 'static>(
    work: impl Future<Output = Result<T, LifecycleError>> + Send + 'static,
) -> Result<T, LifecycleError> {
    tokio::spawn(work).await.map_err(|_| LifecycleError::Task)?
}

/// The start-up steps that follow a successful Store open (the open itself backs up, migrates
/// and replays the journals that have no live lock).
async fn start<H: Host>(host: &H, opened: OpenedStore) -> Result<Running<H>, LifecycleError> {
    let store = opened.store;
    let heartbeat = Heartbeat::start(store.clone());
    match start_services(host, &store).await {
        Ok((sessions, worker, engine)) => Ok(Running {
            sessions,
            worker,
            engine,
            heartbeat,
            store,
        }),
        Err(error) => {
            heartbeat.stop().await;
            deregister(&store).await;
            Err(error)
        }
    }
}

async fn start_services<H: Host>(
    host: &H,
    store: &Store,
) -> Result<(Arc<SessionRegistry>, WorkerHandle, H::Engine), LifecycleError> {
    ensure_roster(host, store).await?;
    let sessions = Arc::new(SessionRegistry::new(store.clone(), host.time()));
    let engine = host.engine()?;
    let gateway = Arc::new(EngineGateway::new(
        engine.clone(),
        Arc::clone(&sessions),
        Arc::clone(&sessions),
    ));
    let worker = match worker::start(
        host.worker_store(store.clone()),
        gateway,
        host.worker_clock(),
    )
    .await
    {
        Ok(worker) => worker,
        Err(error) => {
            if tokio::spawn(engine.shutdown_handle()).await.is_err() {
                tracing::error!(
                    "the engine factory shutdown task failed after worker startup failure"
                );
            }
            return Err(error.into());
        }
    };
    sessions.on_job_queued(worker.wake_signal());
    Ok((sessions, worker, engine))
}

/// First launch: the 25 computer Players, with the pinned range, in one transaction. The test
/// is "no computer Player stored", so a first launch that failed here is completed next time.
/// The read only skips the work; the store repeats the test atomically with the insert.
async fn ensure_roster<H: Host>(host: &H, store: &Store) -> Result<(), LifecycleError> {
    if !store.roster_indexes().await?.is_empty() {
        return Ok(());
    }
    let roster = RosterGen::new(
        host.roster_seed()?,
        uci_range_from_engine(PINNED_UCI_ELO_RANGE),
    )
    .default_roster()?;
    store
        .insert_roster_if_none(roster.iter().map(NewComputer::from).collect())
        .await?;
    Ok(())
}

/// The shutdown order of IFP-APP-05 and C7. CR-53 (draft) section 8 is to be reconciled here.
async fn stop<H: Host>(running: Running<H>, deadline: tokio::time::Instant) -> ShutdownReport {
    let Running {
        sessions,
        worker,
        engine,
        heartbeat,
        store,
    } = running;
    // `biased`: the worker is told to stop claiming before the first session is suspended. Its
    // join is awaited to the end, however long it takes (FIND-AW-04).
    let (worker, suspended) = tokio::join!(biased; worker.stop(deadline), sessions.shutdown());
    if let Err(error) = &suspended {
        tracing::error!(?error, "a game session could not be suspended");
    }
    // Keep Store and heartbeat cleanup in this task even if a shutdown implementation panics.
    let engine_shutdown: EngineShutdownHandle = engine.shutdown_handle();
    let engine_failed = tokio::spawn(engine_shutdown).await.is_err();
    if engine_failed {
        tracing::error!("the engine pool shutdown task failed");
    }
    let heartbeat_failed = heartbeat.stop().await;
    deregister(&store).await;
    drop(sessions);
    drop(store);
    ShutdownReport {
        worker: Some(worker),
        suspend_failed: suspended.is_err(),
        task_failed: engine_failed || heartbeat_failed,
    }
}

async fn deregister(store: &Store) {
    if let Err(error) = store.deregister_process().await {
        tracing::warn!(?error, "the process could not be deregistered");
    }
}

#[cfg(test)]
#[cfg(feature = "test-support")]
mod tests;

#[cfg(test)]
#[path = "core/api_tests.rs"]
mod api_tests;
