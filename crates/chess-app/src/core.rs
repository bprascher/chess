//! DD-APP-01 life cycle: start-up (SEQ-APP-07), recovery mode and shutdown (IFP-APP-05, SDD
//! 11.9 C5 to C7).
//!
//! Crate-private on purpose. The public `Core` of IFP-APP-01 needs types that do not exist yet
//! (protocol, `OpenError`, `CoreConfig`, `Seams`, the diagnostic log); see
//! `docs/engineering/step-chess-app-core-lifecycle-evidence.md`.
//!
//! Rules that shape the code:
//! - `Ready` is published only after the worker's readiness acknowledgement, also after a
//!   recovery command.
//! - Shutdown and recovery run on their own tasks: a caller that gives up cannot leave them
//!   half done. In particular `WorkerHandle::stop` is never dropped (FIND-AW-04).
//! - The Store is released only after the worker has been joined, every session actor has
//!   ended and the engine pool has shut down.

use std::future::Future;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use chess_domain::{RosterError, RosterGen, RosterSeed, TimeSource};
use chess_engine::{EnginePool, PINNED_UCI_ELO_RANGE};
use chess_store::{
    NewComputer, OpenedStore, PROCESS_HEARTBEAT_EVERY, SetAside, Store, StoreError, StoreOptions,
};
use thiserror::Error;
use tokio::sync::{Mutex, OwnedRwLockReadGuard, RwLock, watch};
use tokio::task::JoinHandle;

use crate::analysis::worker::{self, StopReport, WorkerClock, WorkerHandle, WorkerStore};
use crate::convert::uci_range_from_engine;
use crate::gateway::{EngineFactory, EngineGateway};
use crate::recovery::{CoreRecovery, RecoveryError, RecoveryProblem};
use crate::session::SessionRegistry;

/// An engine factory that can also shut its processes down.
pub(crate) trait CoreEngine: EngineFactory + Clone + Send + Sync + 'static {
    fn shutdown_pool(&self) -> impl Future<Output = ()> + Send;
}

impl CoreEngine for EnginePool {
    async fn shutdown_pool(&self) {
        self.shutdown().await;
    }
}

/// The edges of the life cycle. Building any of them must not contact the engine (C6).
pub(crate) trait Host: Send + Sync + 'static {
    type Engine: CoreEngine<Handle: 'static>;
    type WorkerStore: WorkerStore;
    type Clock: WorkerClock;

    fn store_options(&self) -> StoreOptions;
    fn time(&self) -> Arc<dyn TimeSource>;
    /// The seed of the first-launch roster, from the random source.
    fn roster_seed(&self) -> RosterSeed;
    fn engine(&self) -> Self::Engine;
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
    #[error(transparent)]
    Worker(#[from] worker::WorkerStartError),
    #[error("a life-cycle task failed")]
    Task,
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

    async fn stop(self) {
        self.stop.send_replace(true);
        if self.task.await.is_err() {
            tracing::error!("the process heartbeat task failed");
        }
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
}

/// What shutdown observed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct ShutdownReport {
    /// `None` when no worker was running.
    pub(crate) worker: Option<StopReport>,
    /// A session could not be suspended; its next resume recovers it from the journal.
    pub(crate) suspend_failed: bool,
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
        let options = host.store_options();
        let data_dir = options.data_dir.clone();
        let (phase, parts) = match Store::open(options).await {
            Ok(opened) => (
                Phase::Ready,
                Parts::Running(Box::new(start(&host, opened).await?)),
            ),
            Err(error) => match CoreRecovery::from_store_error(data_dir, &error) {
                Some(recovery) => {
                    let crate::recovery::RecoveryState::NeedsRecovery(problem) = recovery.state();
                    (Phase::NeedsRecovery(problem), Parts::Recovery(recovery))
                }
                None => return Err(error.into()),
            },
        };
        Ok(Self {
            phase: Arc::new(watch::Sender::new(phase)),
            admission: Arc::default(),
            inner: Arc::new(Inner {
                host,
                parts: Mutex::new(parts),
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
            let running = start(&inner.host, opened).await?;
            *parts = Parts::Running(Box::new(running));
            publish_ready(&phase);
            Ok(set_aside)
        })
        .await
    }

    /// `RestoreBackup{confirmed}`.
    pub(crate) async fn restore_backup(
        &self,
        confirmed: bool,
        backup: PathBuf,
    ) -> Result<chess_store::RestoreReport, LifecycleError> {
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
            let running = start(&inner.host, opened).await?;
            *parts = Parts::Running(Box::new(running));
            publish_ready(&phase);
            Ok(report)
        })
        .await
    }

    /// IFP-APP-05. Idempotent: a second call returns when the first has finished. Dropping the
    /// returned future does not stop the shutdown.
    pub(crate) async fn shutdown(&self, deadline: Duration) -> ShutdownReport {
        let deadline = tokio::time::Instant::now() + deadline;
        // Admission closes here, before anything is awaited.
        self.phase.send_if_modified(|phase| {
            let first = !matches!(phase, Phase::ShuttingDown | Phase::Closed);
            if first {
                *phase = Phase::ShuttingDown;
            }
            first
        });
        let (inner, phase) = (Arc::clone(&self.inner), Arc::clone(&self.phase));
        let admission = Arc::clone(&self.admission);
        let task = tokio::spawn(async move {
            // No new claims while the admitted commands drain (IFP-APP-05). The lock is not
            // held across the drain, because an admitted command may need it.
            if let Parts::Running(running) = &*inner.parts.lock().await {
                running.worker.request_stop();
            }
            // Waits for the admitted commands, so that none creates a session behind us.
            let _closed = admission.write_owned().await;
            let mut parts = inner.parts.lock().await;
            let report = match std::mem::replace(&mut *parts, Parts::Gone) {
                Parts::Running(running) => stop(*running, deadline).await,
                Parts::Recovery(_) | Parts::Gone => ShutdownReport::default(),
            };
            phase.send_replace(Phase::Closed);
            report
        });
        task.await.unwrap_or_else(|_| {
            tracing::error!("the shutdown task failed");
            ShutdownReport::default()
        })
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
    let engine = host.engine();
    let gateway = Arc::new(EngineGateway::new(
        engine.clone(),
        Arc::clone(&sessions),
        Arc::clone(&sessions),
    ));
    let worker = worker::start(
        host.worker_store(store.clone()),
        gateway,
        host.worker_clock(),
    )
    .await?;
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
        host.roster_seed(),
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
    engine.shutdown_pool().await;
    heartbeat.stop().await;
    deregister(&store).await;
    drop(sessions);
    drop(store);
    ShutdownReport {
        worker: Some(worker),
        suspend_failed: suspended.is_err(),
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
