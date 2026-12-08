//! DD-APP-09/10 bounded session mailbox and journal-first state updates.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use chess_domain::{
    Fact, Game, GameCommand, GameContext, GameError, GameId, GameResult, GameState, GameStatus,
    GameView, Matchup, Mode, MoveCheck, PlayerKind, Policy, SetupError, Stamp, TimeSource,
    TimeTotals, WallMs, time_accrual,
};
use chess_rules::{
    Fen, Move, PgnDate, PgnGame, PgnNode, PgnResult, Position, Side, TimeControl, canonical_form,
};
use chess_store::journal::JournalWriter;
use chess_store::{AbortRequest, FinalizeRequest, GameRecord, MoveRow, Store, StoreError};
use sha2::{Digest, Sha256};
use thiserror::Error;
use tokio::sync::{Notify, mpsc, oneshot, watch};

use crate::journal_codec::{self, CodecError, RecordCtx};
use crate::resume::{self, ResumeAppError, ResumePlan};
use crate::setup::{GameSetupError, PreparedStart};

const MAILBOX_CAPACITY: usize = 64;
const MAILBOX_SEND_TIMEOUT: Duration = Duration::from_secs(2);

#[derive(Debug, Error)]
pub enum SessionError {
    #[error(transparent)]
    Domain(#[from] GameError),
    #[error(transparent)]
    Journal(#[from] chess_store::JournalError),
    #[error(transparent)]
    Codec(#[from] CodecError),
    #[error(transparent)]
    Store(#[from] StoreError),
    #[error("the game ended and requires terminal finalization")]
    TerminalFinalizePending,
    #[error("this action requires confirmation")]
    ConfirmationRequired,
    #[error("the session mailbox is full")]
    MailboxFull,
    #[error("the session has exited")]
    Closed,
    #[error("terminal game data is incomplete")]
    TerminalData,
}

#[derive(Debug, Error)]
pub enum SessionRegistryError {
    #[error(transparent)]
    Setup(#[from] GameSetupError),
    #[error(transparent)]
    InvalidSetup(#[from] SetupError),
    #[error(transparent)]
    Resume(#[from] ResumeAppError),
    #[error(transparent)]
    Codec(#[from] CodecError),
    #[error(transparent)]
    Session(#[from] SessionError),
    #[error("the game has no active writable session")]
    NoWritableSession,
    #[error("the game has a terminal replay awaiting finalization")]
    TerminalFinalizePending,
    #[error("the terminal game was finalized during resume")]
    GameFinalized,
}

enum Message {
    Snapshot(oneshot::Sender<GameView>),
    HumanMove {
        mv: Move,
        expected_ply: u32,
        reply: oneshot::Sender<Result<GameView, SessionError>>,
    },
    MarkAnalysisUsed {
        action: chess_domain::Action,
        reply: oneshot::Sender<Result<bool, crate::gateway::GatewayError>>,
    },
    Abort {
        confirmed: bool,
        reply: oneshot::Sender<Result<GameView, SessionError>>,
    },
    Resign {
        side: chess_rules::Side,
        confirmed: bool,
        reply: oneshot::Sender<Result<GameView, SessionError>>,
    },
    Shutdown {
        reply: oneshot::Sender<Result<(), SessionError>>,
    },
}

#[derive(Clone)]
pub struct SessionHandle {
    game_id: GameId,
    sender: mpsc::Sender<Message>,
    snapshot: watch::Receiver<Game>,
}

impl SessionHandle {
    pub const fn game_id(&self) -> GameId {
        self.game_id
    }

    pub async fn snapshot(&self) -> Result<GameView, SessionError> {
        let (reply, receiver) = oneshot::channel();
        self.send(Message::Snapshot(reply)).await?;
        receiver.await.map_err(|_| SessionError::Closed)
    }

    fn context(&self) -> GameContext {
        self.snapshot.borrow().context()
    }

    fn game_snapshot(&self) -> Game {
        self.snapshot.borrow().clone()
    }

    /// Front-end moves are always marked Human here. The wire-facing handle cannot claim an
    /// engine move; EngineGateway/session integration will add that internal path.
    pub async fn make_move(&self, mv: Move, expected_ply: u32) -> Result<GameView, SessionError> {
        let (reply, receiver) = oneshot::channel();
        self.send(Message::HumanMove {
            mv,
            expected_ply,
            reply,
        })
        .await?;
        receiver.await.map_err(|_| SessionError::Closed)?
    }

    pub async fn abort(&self, confirmed: bool) -> Result<GameView, SessionError> {
        let (reply, receiver) = oneshot::channel();
        self.send(Message::Abort { confirmed, reply }).await?;
        receiver.await.map_err(|_| SessionError::Closed)?
    }

    pub async fn resign(
        &self,
        side: chess_rules::Side,
        confirmed: bool,
    ) -> Result<GameView, SessionError> {
        let (reply, receiver) = oneshot::channel();
        self.send(Message::Resign {
            side,
            confirmed,
            reply,
        })
        .await?;
        receiver.await.map_err(|_| SessionError::Closed)?
    }

    async fn shutdown(&self) -> Result<(), SessionError> {
        let (reply, receiver) = oneshot::channel();
        // Shutdown waits for the actor to drain and release its resources (IFP-APP-05).
        // An ordinary send timeout here would leave a live actor without a shutdown request.
        self.sender
            .send(Message::Shutdown { reply })
            .await
            .map_err(|_| SessionError::Closed)?;
        receiver.await.map_err(|_| SessionError::Closed)?
    }

    pub(crate) async fn mark_analysis_used(
        &self,
        action: chess_domain::Action,
    ) -> Result<bool, crate::gateway::GatewayError> {
        let (reply, receiver) = oneshot::channel();
        self.send(Message::MarkAnalysisUsed { action, reply })
            .await
            .map_err(crate::gateway::GatewayError::Session)?;
        receiver
            .await
            .map_err(|_| crate::gateway::GatewayError::Session(SessionError::Closed))?
    }

    async fn send(&self, message: Message) -> Result<(), SessionError> {
        match tokio::time::timeout(MAILBOX_SEND_TIMEOUT, self.sender.send(message)).await {
            Ok(Ok(())) => Ok(()),
            Ok(Err(_)) => Err(SessionError::Closed),
            Err(_) => Err(SessionError::MailboxFull),
        }
    }
}

pub struct SessionRegistry {
    store: Store,
    time: Arc<dyn TimeSource>,
    sessions: Mutex<HashMap<GameId, SessionHandle>>,
    /// Every actor task holds a receiver: `closed()` completes when all have ended.
    actors: watch::Sender<()>,
    /// Set by Core once the analysis worker runs.
    job_queued: Arc<OnceLock<Arc<Notify>>>,
}

impl SessionRegistry {
    pub fn new(store: Store, time: Arc<dyn TimeSource>) -> Self {
        Self {
            store,
            time,
            sessions: Mutex::new(HashMap::new()),
            actors: watch::Sender::new(()),
            job_queued: Arc::default(),
        }
    }

    /// Spawn a session only after GameSetupService has committed the row and Start record.
    pub fn create_session(
        &self,
        prepared: PreparedStart,
    ) -> Result<SessionHandle, SessionRegistryError> {
        let initial = Game::new(prepared.setup, prepared.stamp)?;
        Ok(self.spawn_if_absent(
            initial.game,
            prepared.writer,
            TimeTotals::default(),
            prepared.stamp.mono,
        ))
    }

    pub async fn resume(&self, game_id: GameId) -> Result<SessionHandle, SessionRegistryError> {
        if let Some(handle) = self.lookup(game_id) {
            return Ok(handle);
        }
        match resume::resume_game(&self.store, game_id, self.time.as_ref()).await? {
            ResumePlan::Active(resumed) => {
                let facts = resumed
                    .recovered
                    .records
                    .iter()
                    .map(journal_codec::record_to_fact)
                    .collect::<Result<Vec<_>, _>>()?;
                let totals = TimeTotals::seed_from_facts(&facts);
                Ok(self.spawn_if_absent(resumed.game, resumed.writer, totals, self.time.mono()))
            }
            ResumePlan::Terminal {
                game,
                outcome,
                writer,
                recovered,
            } => {
                let facts = recovered
                    .records
                    .iter()
                    .map(journal_codec::record_to_fact)
                    .collect::<Result<Vec<_>, _>>()?;
                let totals = TimeTotals::seed_from_facts(&facts);
                finalize_terminal_replay(
                    &self.store,
                    game,
                    outcome,
                    writer,
                    totals,
                    self.time.as_ref(),
                )
                .await?;
                wake_worker(&self.job_queued);
                Err(SessionRegistryError::GameFinalized)
            }
            ResumePlan::Final(_) => Err(SessionRegistryError::NoWritableSession),
        }
    }

    pub fn handle(&self, game_id: GameId) -> Option<SessionHandle> {
        self.lookup(game_id)
    }

    /// Where a finished game announces that its analysis job is queued.
    pub(crate) fn on_job_queued(&self, signal: Arc<Notify>) {
        // A registry belongs to one worker; a second signal would be a wiring error.
        if self.job_queued.set(signal).is_err() {
            tracing::error!("the analysis wake signal was already set");
        }
    }

    /// Suspend every live actor durably, then release its journal lock. Core stops dispatching
    /// new front-end commands before calling this during shutdown.
    pub(crate) async fn shutdown(&self) -> Result<(), SessionError> {
        let handles = lock(&self.sessions).values().cloned().collect::<Vec<_>>();
        let mut first_error = None;
        for handle in handles {
            match handle.shutdown().await {
                Ok(()) => {}
                // The actor ended with its game: there was nothing left to suspend.
                Err(SessionError::Closed) if handle.context().state.is_finished() => {}
                Err(error) => {
                    first_error.get_or_insert(error);
                }
            }
        }
        // Drop the mailbox senders, then wait until every actor has released its Store and
        // journal.
        lock(&self.sessions).clear();
        self.actors.closed().await;
        first_error.map_or(Ok(()), Err)
    }

    fn lookup(&self, game_id: GameId) -> Option<SessionHandle> {
        let mut sessions = lock(&self.sessions);
        if sessions
            .get(&game_id)
            .is_some_and(|handle| handle.sender.is_closed())
        {
            sessions.remove(&game_id);
        }
        sessions.get(&game_id).cloned()
    }

    fn spawn_if_absent(
        &self,
        game: Game,
        writer: JournalWriter,
        totals: TimeTotals,
        last_mono: chess_domain::MonoMs,
    ) -> SessionHandle {
        let game_id = game.setup().game_id;
        let mut sessions = lock(&self.sessions);
        if let Some(handle) = sessions.get(&game_id) {
            if !handle.sender.is_closed() {
                return handle.clone();
            }
        }
        sessions.remove(&game_id);
        let handle = self.spawn(game, writer, totals, last_mono);
        sessions.insert(game_id, handle.clone());
        handle
    }

    fn spawn(
        &self,
        game: Game,
        writer: JournalWriter,
        totals: TimeTotals,
        last_mono: chess_domain::MonoMs,
    ) -> SessionHandle {
        let (sender, receiver) = mpsc::channel(MAILBOX_CAPACITY);
        let (snapshot_tx, snapshot_rx) = watch::channel(game.clone());
        let handle = SessionHandle {
            game_id: game.setup().game_id,
            sender,
            snapshot: snapshot_rx,
        };
        let actor = run_session(
            game,
            writer,
            self.store.clone(),
            Arc::clone(&self.time),
            totals,
            last_mono,
            snapshot_tx,
            receiver,
        );
        let running = self.actors.subscribe();
        let job_queued = Arc::clone(&self.job_queued);
        let last = handle.snapshot.clone();
        tokio::spawn(async move {
            actor.await;
            // A finished game has had its analysis job queued by the finalize transaction.
            if last.borrow().context().state.is_finished() {
                wake_worker(&job_queued);
            }
            drop(running);
        });
        handle
    }
}

impl crate::gateway::GameContextProvider for SessionRegistry {
    async fn context(&self, game_id: GameId) -> Result<GameContext, crate::gateway::ContextError> {
        if let Some(handle) = self.handle(game_id) {
            return Ok(handle.context());
        }
        stored_game_context(&self.store, game_id)
            .await
            .map_err(context_error)
    }
}

impl crate::gateway::LiveGameProvider for SessionRegistry {
    fn live_game(&self, game_id: GameId) -> Option<Game> {
        self.handle(game_id).map(|handle| handle.game_snapshot())
    }
}

impl crate::gateway::AnalysisUsedSink for SessionRegistry {
    async fn mark_analysis_used(
        &self,
        game_id: GameId,
        action: chess_domain::Action,
    ) -> Result<bool, crate::gateway::GatewayError> {
        let handle = self.handle(game_id).ok_or(SessionError::Closed)?;
        handle.mark_analysis_used(action).await
    }
}

impl<T> crate::gateway::GameContextProvider for Arc<T>
where
    T: crate::gateway::GameContextProvider,
{
    async fn context(&self, game_id: GameId) -> Result<GameContext, crate::gateway::ContextError> {
        (**self).context(game_id).await
    }
}

impl<T> crate::gateway::LiveGameProvider for Arc<T>
where
    T: crate::gateway::LiveGameProvider,
{
    fn live_game(&self, game_id: GameId) -> Option<Game> {
        (**self).live_game(game_id)
    }
}

impl<T> crate::gateway::AnalysisUsedSink for Arc<T>
where
    T: crate::gateway::AnalysisUsedSink,
{
    async fn mark_analysis_used(
        &self,
        game_id: GameId,
        action: chess_domain::Action,
    ) -> Result<bool, crate::gateway::GatewayError> {
        (**self).mark_analysis_used(game_id, action).await
    }
}

fn wake_worker(job_queued: &OnceLock<Arc<Notify>>) {
    if let Some(signal) = job_queued.get() {
        signal.notify_one();
    }
}

pub(crate) fn context_error(error: StoreError) -> crate::gateway::ContextError {
    match error {
        StoreError::Busy | StoreError::Unavailable { .. } => {
            crate::gateway::ContextError::Transient
        }
        _ => crate::gateway::ContextError::Unavailable,
    }
}

async fn stored_game_context(store: &Store, game_id: GameId) -> Result<GameContext, StoreError> {
    let game = store.get_game(game_id).await?;
    let moves = store.game_moves(game_id).await?;
    context_of(store, game, moves).await
}

/// The context of a game with no live session, from its stored rows.
pub(crate) async fn context_of(
    store: &Store,
    game: GameRecord,
    moves: Vec<MoveRow>,
) -> Result<GameContext, StoreError> {
    let turn = if let Some(last) = moves.last() {
        Position::from_fen(&Fen::parse(&last.fen_after).map_err(|_| StoreError::InvariantViolated)?)
            .turn()
    } else if let Some(start) = game.start_fen.as_deref() {
        Position::from_fen(&Fen::parse(start).map_err(|_| StoreError::InvariantViolated)?).turn()
    } else {
        Side::White
    };
    // SDD 11.9 C2: an imported game has no mode or matchup and need not have players.
    if game.status == GameStatus::Imported {
        return Ok(imported_context(turn));
    }
    let white_id = game.white.ok_or(StoreError::InvariantViolated)?;
    let black_id = game.black.ok_or(StoreError::InvariantViolated)?;
    let white = store.get_player(white_id).await?;
    let black = store.get_player(black_id).await?;
    let matchup = game.matchup.ok_or(StoreError::InvariantViolated)?;
    let mode = game.mode.ok_or(StoreError::InvariantViolated)?;
    let state = match game.status {
        GameStatus::InProgress => GameState::Suspended,
        GameStatus::Completed => GameState::Completed,
        GameStatus::Aborted => GameState::Aborted,
        GameStatus::Voided => GameState::Voided,
        GameStatus::Imported => GameState::Finalized,
    };
    Ok(GameContext {
        mode,
        matchup,
        state,
        turn,
        white_kind: white.kind,
        black_kind: black.kind,
        pending_offer: None,
        offer_blocked_for: None,
    })
}

/// A finished context for an imported game. Mode, matchup and player kinds are placeholders for
/// this context only: they are never stored or shown. For a finished state the domain policy
/// reads the state, not these (SDD 11.9 C2).
fn imported_context(turn: Side) -> GameContext {
    GameContext {
        mode: Mode::Strict,
        matchup: Matchup::HumanHuman,
        state: GameState::Finalized,
        turn,
        white_kind: PlayerKind::Human,
        black_kind: PlayerKind::Human,
        pending_offer: None,
        offer_blocked_for: None,
    }
}

async fn run_session(
    mut game: Game,
    writer: JournalWriter,
    store: Store,
    time: Arc<dyn TimeSource>,
    mut totals: TimeTotals,
    mut last_mono: chess_domain::MonoMs,
    snapshot_tx: watch::Sender<Game>,
    mut receiver: mpsc::Receiver<Message>,
) {
    while let Some(message) = receiver.recv().await {
        match message {
            Message::Snapshot(reply) => {
                let _ = reply.send(game.view(time.stamp()));
            }
            Message::MarkAnalysisUsed { action, reply } => {
                let game_id = game.setup().game_id;
                let context = game.context();
                let result = match Policy::check(action, &context) {
                    Err(denied) => Err(crate::gateway::GatewayError::Denied(denied)),
                    Ok(())
                        if context.mode == chess_domain::Mode::Training
                            && context.state.is_in_progress() =>
                    {
                        match store.get_game(game_id).await {
                            Ok(row) if row.analysis_used => Ok(false),
                            Ok(_) => store
                                .set_analysis_used(game_id)
                                .await
                                .map(|()| true)
                                .map_err(SessionError::Store)
                                .map_err(crate::gateway::GatewayError::Session),
                            Err(error) => Err(crate::gateway::GatewayError::Session(
                                SessionError::Store(error),
                            )),
                        }
                    }
                    Ok(()) => Err(crate::gateway::GatewayError::Denied(chess_domain::Denied {
                        reason: if context.state.is_finished() {
                            chess_domain::DeniedReason::GameOver
                        } else {
                            chess_domain::DeniedReason::StateNotAllowed
                        },
                    })),
                };
                let _ = reply.send(result);
            }
            Message::HumanMove {
                mv,
                expected_ply,
                reply,
            } => {
                let stamp = time.stamp();
                let step = match game.decide(
                    GameCommand::Move {
                        mv,
                        expected_ply,
                        actor: chess_domain::Actor::Human,
                    },
                    stamp,
                ) {
                    Ok(step) => step,
                    Err(error) => {
                        let _ = reply.send(Err(SessionError::Domain(error)));
                        continue;
                    }
                };
                let mut next_totals = totals;
                next_totals.add(
                    time_accrual(&game.state(), game.turn()),
                    stamp.mono.0.saturating_sub(last_mono.0),
                );
                match persist_step(&store, &writer, &step, stamp, next_totals).await {
                    Ok(ended) => {
                        game = step.game;
                        snapshot_tx.send_replace(game.clone());
                        totals = next_totals;
                        last_mono = stamp.mono;
                        if ended {
                            let result = writer.close_final().map_err(SessionError::from);
                            let _ = reply.send(result.map(|()| game.view(stamp)));
                            return;
                        }
                        let _ = reply.send(Ok(game.view(stamp)));
                    }
                    Err(error) => {
                        let _ = reply.send(Err(error));
                        return;
                    }
                }
            }
            Message::Abort { confirmed, reply } => {
                if !confirmed {
                    let _ = reply.send(Err(SessionError::ConfirmationRequired));
                    continue;
                }
                let stamp = time.stamp();
                let step = match game.decide(GameCommand::Abort, stamp) {
                    Ok(step) => step,
                    Err(error) => {
                        let _ = reply.send(Err(SessionError::Domain(error)));
                        continue;
                    }
                };
                let mut next_totals = totals;
                next_totals.add(
                    time_accrual(&game.state(), game.turn()),
                    stamp.mono.0.saturating_sub(last_mono.0),
                );
                match persist_step(&store, &writer, &step, stamp, next_totals).await {
                    Ok(ended) => {
                        game = step.game;
                        snapshot_tx.send_replace(game.clone());
                        totals = next_totals;
                        last_mono = stamp.mono;
                        if ended {
                            let result = writer.close_final().map_err(SessionError::from);
                            let _ = reply.send(result.map(|()| game.view(stamp)));
                            return;
                        }
                        let _ = reply.send(Ok(game.view(stamp)));
                    }
                    Err(error) => {
                        let _ = reply.send(Err(error));
                        return;
                    }
                }
            }
            Message::Resign {
                side,
                confirmed,
                reply,
            } => {
                if !confirmed {
                    let _ = reply.send(Err(SessionError::ConfirmationRequired));
                    continue;
                }
                let stamp = time.stamp();
                let step = match game.decide(GameCommand::Resign { side }, stamp) {
                    Ok(step) => step,
                    Err(error) => {
                        let _ = reply.send(Err(SessionError::Domain(error)));
                        continue;
                    }
                };
                let mut next_totals = totals;
                next_totals.add(
                    time_accrual(&game.state(), game.turn()),
                    stamp.mono.0.saturating_sub(last_mono.0),
                );
                match persist_step(&store, &writer, &step, stamp, next_totals).await {
                    Ok(ended) => {
                        game = step.game;
                        snapshot_tx.send_replace(game.clone());
                        totals = next_totals;
                        last_mono = stamp.mono;
                        if ended {
                            let result = writer.close_final().map_err(SessionError::from);
                            let _ = reply.send(result.map(|()| game.view(stamp)));
                            return;
                        }
                        let _ = reply.send(Ok(game.view(stamp)));
                    }
                    Err(error) => {
                        let _ = reply.send(Err(error));
                        return;
                    }
                }
            }
            Message::Shutdown { reply } => {
                let stamp = time.stamp();
                let step = match game.decide(
                    GameCommand::Suspend {
                        cause: chess_domain::SuspendCause::Shutdown,
                    },
                    stamp,
                ) {
                    Ok(step) => step,
                    Err(error) => {
                        // Shutdown ends the actor even when no suspension can be decided; the
                        // next resume recovers from the journal.
                        let _ = reply.send(Err(SessionError::Domain(error)));
                        return;
                    }
                };
                let mut next_totals = totals;
                next_totals.add(
                    time_accrual(&game.state(), game.turn()),
                    stamp.mono.0.saturating_sub(last_mono.0),
                );
                match persist_step(&store, &writer, &step, stamp, next_totals).await {
                    Ok(false) => {
                        game = step.game;
                        snapshot_tx.send_replace(game);
                        let _ = reply.send(Ok(()));
                        return;
                    }
                    Ok(true) => {
                        let _ = reply.send(Err(SessionError::TerminalData));
                        return;
                    }
                    Err(error) => {
                        let _ = reply.send(Err(error));
                        return;
                    }
                }
            }
        }
    }
}

async fn persist_step(
    store: &Store,
    writer: &JournalWriter,
    step: &chess_domain::Step,
    stamp: Stamp,
    totals: TimeTotals,
) -> Result<bool, SessionError> {
    let game_id = step.game.setup().game_id;
    let mut records = Vec::with_capacity(step.facts.len());
    let mut finalization = None;
    let mut abort = None;
    for fact in &step.facts {
        let move_check = move_check_for_fact(fact, &step.game);
        let (record, terminal) = match fact {
            Fact::Ended { outcome } => {
                let end_time = match step.ended {
                    Some(_) => stamp.wall,
                    None => return Err(SessionError::TerminalData),
                };
                let content_hash = content_hash(store, &step.game, Some(outcome.result)).await?;
                let analysis_used = store.get_game(game_id).await?.analysis_used;
                let eco = step.game.eco().map(|e| e.code.clone());
                let opening_name = step.game.eco().map(|e| e.name.clone());
                let inputs = crate::journal_codec::FinalizeInputs {
                    ended_at: end_time.0,
                    eco,
                    opening_name,
                    analysis_used,
                    content_hash,
                    white_time_used_ms: totals.white_used_ms,
                    black_time_used_ms: totals.black_used_ms,
                    total_active_ms: totals.total_active_ms,
                };
                (
                    journal_codec::assemble_game_end(*outcome, inputs.clone())?,
                    TerminalWrite::GameEnd(inputs, *outcome),
                )
            }
            Fact::Aborted => {
                let content_hash = content_hash(store, &step.game, None).await?;
                (
                    journal_codec::assemble_abort(stamp.wall.0, content_hash.clone()),
                    TerminalWrite::Abort(stamp.wall, content_hash),
                )
            }
            _ => (
                journal_codec::fact_to_record(fact, &RecordCtx { stamp, move_check })?,
                TerminalWrite::None,
            ),
        };
        let seq = match writer.append(record.clone()).await {
            Ok(seq) => seq,
            Err(error) => {
                if !records.is_empty() {
                    store.apply_records(game_id, records).await?;
                }
                return Err(SessionError::Journal(error));
            }
        };
        let mut persisted = record;
        persisted.seq = seq;
        match terminal {
            TerminalWrite::GameEnd(inputs, outcome) => {
                finalization = Some((inputs, outcome, seq));
            }
            TerminalWrite::Abort(ended_at, content_hash) => {
                abort = Some((ended_at, content_hash, seq));
            }
            TerminalWrite::None => records.push(persisted),
        }
    }
    if !records.is_empty() {
        store.apply_records(game_id, records).await?;
    }
    if let Some((inputs, outcome, final_journal_seq)) = finalization {
        store
            .finalize_game(FinalizeRequest {
                game: game_id,
                result: outcome.result,
                termination: outcome.reason.termination_text().to_owned(),
                ended_at: WallMs(inputs.ended_at),
                white_time_used_ms: inputs.white_time_used_ms,
                black_time_used_ms: inputs.black_time_used_ms,
                total_active_ms: inputs.total_active_ms,
                eco: inputs.eco,
                opening_name: inputs.opening_name,
                analysis_used: inputs.analysis_used,
                content_hash: inputs.content_hash,
                final_journal_seq: u64::from(final_journal_seq),
            })
            .await?;
        return Ok(true);
    }
    if let Some((ended_at, content_hash, final_journal_seq)) = abort {
        store
            .abort_game(AbortRequest {
                game: game_id,
                ended_at,
                content_hash,
                final_journal_seq: u64::from(final_journal_seq),
            })
            .await?;
        return Ok(true);
    }
    Ok(false)
}

enum TerminalWrite {
    None,
    GameEnd(crate::journal_codec::FinalizeInputs, chess_domain::Outcome),
    Abort(WallMs, String),
}

async fn finalize_terminal_replay(
    store: &Store,
    game: Game,
    outcome: chess_domain::Outcome,
    writer: JournalWriter,
    totals: TimeTotals,
    time: &dyn TimeSource,
) -> Result<(), SessionError> {
    let stamp = time.stamp();
    let step = game.decide(GameCommand::ResolveTerminal, stamp)?;
    let ended_at = step
        .game
        .plies()
        .last()
        .map(|ply| ply.played_at)
        .ok_or(SessionError::TerminalData)?;
    let content_hash = content_hash(store, &step.game, Some(outcome.result)).await?;
    let game_id = step.game.setup().game_id;
    let analysis_used = store.get_game(game_id).await?.analysis_used;
    let inputs = crate::journal_codec::FinalizeInputs {
        ended_at: ended_at.0,
        eco: step.game.eco().map(|e| e.code.clone()),
        opening_name: step.game.eco().map(|e| e.name.clone()),
        analysis_used,
        content_hash,
        white_time_used_ms: totals.white_used_ms,
        black_time_used_ms: totals.black_used_ms,
        total_active_ms: totals.total_active_ms,
    };
    let mut record = journal_codec::assemble_game_end(outcome, inputs.clone())?;
    // D-85: finalization uses the last move's time; the record itself records detection time.
    record.wall_ms = stamp.wall.0;
    let seq = writer.append(record.clone()).await?;
    record.seq = seq;
    let game_id = step.game.setup().game_id;
    store
        .finalize_game(FinalizeRequest {
            game: game_id,
            result: outcome.result,
            termination: outcome.reason.termination_text().to_owned(),
            ended_at: WallMs(inputs.ended_at),
            white_time_used_ms: inputs.white_time_used_ms,
            black_time_used_ms: inputs.black_time_used_ms,
            total_active_ms: inputs.total_active_ms,
            eco: inputs.eco,
            opening_name: inputs.opening_name,
            analysis_used: inputs.analysis_used,
            content_hash: inputs.content_hash,
            final_journal_seq: seq,
        })
        .await?;
    writer.close_final()?;
    Ok(())
}

async fn content_hash(
    store: &Store,
    game: &Game,
    result: Option<GameResult>,
) -> Result<String, SessionError> {
    let setup = game.setup();
    let row = store.get_game(setup.game_id).await?;
    let started_at = row.started_at.ok_or(SessionError::TerminalData)?;
    let white = store.get_player(setup.white.player).await?;
    let black = store.get_player(setup.black.player).await?;
    let mut pgn = PgnGame::new(
        setup.start.position(),
        game.plies()
            .iter()
            .map(|ply| PgnNode::new(ply.mv))
            .collect(),
        match result {
            Some(GameResult::WhiteWins) => PgnResult::WhiteWins,
            Some(GameResult::BlackWins) => PgnResult::BlackWins,
            Some(GameResult::Draw) => PgnResult::Draw,
            None => PgnResult::Unknown,
        },
    );
    pgn.tags.white = white.name;
    pgn.tags.black = black.name;
    pgn.tags.date = pgn_date_from_wall(started_at);
    pgn.tags.time_control = setup
        .clock
        .map(|clock| -> Result<TimeControl, SessionError> {
            let text = clock.to_spec_text();
            let (seconds, increment) = text.split_once('+').ok_or(SessionError::TerminalData)?;
            Ok(TimeControl {
                seconds: seconds.parse().map_err(|_| SessionError::TerminalData)?,
                increment: Some(increment.parse().map_err(|_| SessionError::TerminalData)?),
            })
        })
        .transpose()?;
    let digest = Sha256::digest(canonical_form(&pgn));
    let mut hex = String::with_capacity(64);
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    for &byte in digest.iter() {
        hex.push(char::from(DIGITS[usize::from(byte >> 4)]));
        hex.push(char::from(DIGITS[usize::from(byte & 0x0f)]));
    }
    Ok(format!("sha256:v1:{hex}"))
}

fn pgn_date_from_wall(started_at: WallMs) -> PgnDate {
    let days = started_at.0.div_euclid(86_400_000);
    let shifted = days.saturating_add(719_468);
    let era = if shifted >= 0 {
        shifted
    } else {
        shifted.saturating_sub(146_096)
    }
    .div_euclid(146_097);
    let day_of_era = shifted.saturating_sub(era.saturating_mul(146_097));
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let mut year = year_of_era.saturating_add(era.saturating_mul(400));
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_prime = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_prime + 2) / 5 + 1;
    let month = month_prime + if month_prime < 10 { 3 } else { -9 };
    if month <= 2 {
        year = year.saturating_add(1);
    }
    PgnDate::new(
        u16::try_from(year).ok(),
        u8::try_from(month).ok(),
        u8::try_from(day).ok(),
    )
}

#[cfg(test)]
mod tests {
    use super::{SessionHandle, pgn_date_from_wall};
    use chess_domain::{
        Action, Category, Game, GameContext, GameId, GameResult, GameSetup, GameState, Matchup,
        Mode, MonoMs, PlayerId, PlayerKind, Policy, Seat, Stamp, StartPosition, TimeSource, WallMs,
    };
    use chess_engine::{FakeEngine, SearchLimits, SearchPosition, SearchRequest};
    use chess_rules::Side;
    use chess_store::{
        DataDir, FinalizeRequest, NewComputer, NewGame, NewPlayer, Store, StoreOptions,
    };
    use std::sync::Arc;
    use tempfile::TempDir;
    use tokio::sync::{mpsc, watch};

    struct TestTime;

    impl TimeSource for TestTime {
        fn mono(&self) -> MonoMs {
            MonoMs(1)
        }

        fn wall(&self) -> WallMs {
            WallMs(1)
        }
    }

    #[test]
    fn terminal_hash_date_uses_the_started_at_utc_day() {
        assert_eq!(
            pgn_date_from_wall(WallMs(1_700_000_000_000)).to_string(),
            "2023.11.14"
        );
    }

    #[tokio::test]
    async fn context_snapshot_does_not_wait_for_a_blocked_actor_mailbox() {
        let expected = GameContext {
            mode: Mode::Strict,
            matchup: Matchup::HumanHuman,
            state: GameState::AwaitingMove,
            turn: Side::White,
            white_kind: PlayerKind::Human,
            black_kind: PlayerKind::Human,
            pending_offer: None,
            offer_blocked_for: None,
        };
        let directory = TempDir::new().expect("temporary data directory");
        let store = Store::open(StoreOptions::new(DataDir::new(directory.path())))
            .await
            .expect("open test store")
            .store;
        let registry = super::SessionRegistry::new(store, Arc::new(TestTime));
        let (sender, mut receiver) = mpsc::channel(1);
        let game = Game::new(
            chess_domain::GameSetup {
                game_id: chess_domain::GameId::from_uuid(uuid::Uuid::from_u128(7)),
                matchup: Matchup::HumanHuman,
                mode: Mode::Strict,
                white: chess_domain::Seat {
                    player: PlayerId::from_uuid(uuid::Uuid::from_u128(8)),
                    kind: PlayerKind::Human,
                },
                black: chess_domain::Seat {
                    player: PlayerId::from_uuid(uuid::Uuid::from_u128(9)),
                    kind: PlayerKind::Human,
                },
                start: chess_domain::StartPosition::Standard,
                clock: None,
            },
            Stamp {
                mono: MonoMs(1),
                wall: WallMs(1),
            },
        )
        .expect("valid game")
        .game;
        // GameContext is used by the actual registry provider from the watch snapshot.
        assert_eq!(game.context().mode, expected.mode);
        let (_snapshot_tx, snapshot) = watch::channel(game);
        let game_id = chess_domain::GameId::from_uuid(uuid::Uuid::from_u128(7));
        let handle = SessionHandle {
            game_id,
            sender,
            snapshot,
        };
        super::lock(&registry.sessions).insert(game_id, handle);

        let actual = <super::SessionRegistry as crate::gateway::GameContextProvider>::context(
            &registry, game_id,
        )
        .await
        .expect("published live context");
        assert_eq!(actual, expected);
        assert!(matches!(
            receiver.try_recv(),
            Err(mpsc::error::TryRecvError::Empty)
        ));
    }

    #[tokio::test]
    async fn non_live_store_context_uses_suspended_state_and_authoritative_rows() {
        let directory = TempDir::new().expect("temporary data directory");
        let store = Store::open(StoreOptions::new(DataDir::new(directory.path())))
            .await
            .expect("open test store")
            .store;
        let [white, black] =
            [11_u128, 12].map(|value| PlayerId::from_uuid(uuid::Uuid::from_u128(value)));
        for (id, name) in [(white, "white"), (black, "black")] {
            store
                .register_player(NewPlayer {
                    id,
                    name: name.to_owned(),
                    start_category: Category::Novice,
                    strict_elo: Category::Novice.baseline(),
                    training_elo: Category::Novice.baseline(),
                    preferences_json: "{}".to_owned(),
                })
                .await
                .expect("register test player");
        }
        let game_id = chess_domain::GameId::from_uuid(uuid::Uuid::from_u128(13));
        store
            .start_game(NewGame {
                id: game_id,
                white,
                black,
                matchup: Matchup::HumanHuman,
                mode: Mode::Strict,
                rated: true,
                start_fen: None,
                clock: None,
                started_at: WallMs(1),
            })
            .await
            .expect("create stored game");
        let registry = super::SessionRegistry::new(store, Arc::new(TestTime));

        let context = <super::SessionRegistry as crate::gateway::GameContextProvider>::context(
            &registry, game_id,
        )
        .await
        .expect("stored context");

        assert_eq!(context.state, GameState::Suspended);
        assert_eq!(context.mode, Mode::Strict);
        assert_eq!(context.matchup, Matchup::HumanHuman);
        assert_eq!(context.turn, Side::White);
        assert_eq!(context.white_kind, PlayerKind::Human);
        assert_eq!(context.black_kind, PlayerKind::Human);
    }

    #[tokio::test]
    async fn completed_store_row_context_permits_post_game_analysis() {
        let directory = TempDir::new().expect("temporary data directory");
        let store = Store::open(StoreOptions::new(DataDir::new(directory.path())))
            .await
            .expect("open test store")
            .store;
        let [white, black] =
            [31_u128, 32].map(|value| PlayerId::from_uuid(uuid::Uuid::from_u128(value)));
        for (id, name) in [(white, "completed-white"), (black, "completed-black")] {
            store
                .register_player(NewPlayer {
                    id,
                    name: name.to_owned(),
                    start_category: Category::Novice,
                    strict_elo: Category::Novice.baseline(),
                    training_elo: Category::Novice.baseline(),
                    preferences_json: "{}".to_owned(),
                })
                .await
                .expect("register test player");
        }
        let generated = chess_domain::RosterGen::new(
            chess_domain::RosterSeed::new(789),
            chess_domain::UciEloRange { min: 0, max: 3500 },
        )
        .generate(Category::Novice, 0, 1, &|_| false)
        .expect("generate computer fixture");
        let computer = PlayerId::from_uuid(generated[0].uuid);
        store
            .insert_computers(vec![NewComputer::from(&generated[0])])
            .await
            .expect("store computer fixture");
        let game_id = chess_domain::GameId::from_uuid(uuid::Uuid::from_u128(33));
        store
            .start_game(NewGame {
                id: game_id,
                white,
                black: computer,
                matchup: Matchup::HumanComputer,
                mode: Mode::Training,
                rated: false,
                start_fen: None,
                clock: None,
                started_at: WallMs(1_700_000_000_000),
            })
            .await
            .expect("create stored game");
        store
            .finalize_game(FinalizeRequest {
                game: game_id,
                result: GameResult::WhiteWins,
                termination: "checkmate".into(),
                ended_at: WallMs(1_700_000_000_100),
                white_time_used_ms: 1_000,
                black_time_used_ms: 2_000,
                total_active_ms: 3_000,
                eco: Some("C20".into()),
                opening_name: Some("King's Pawn".into()),
                analysis_used: false,
                content_hash: "sha256:v1:completed-row".into(),
                final_journal_seq: 1,
            })
            .await
            .expect("finalize stored game");

        let completed_row = store.get_game(game_id).await.expect("read completed row");
        assert_eq!(completed_row.status, chess_domain::GameStatus::Completed);
        assert_eq!(completed_row.mode, Some(Mode::Training));
        assert_eq!(completed_row.matchup, Some(Matchup::HumanComputer));
        assert_eq!(completed_row.white, Some(white));
        assert_eq!(completed_row.black, Some(computer));

        // The registry has no live session for this game, so this is the Store-row path.
        let registry = super::SessionRegistry::new(store, Arc::new(TestTime));
        let context = <super::SessionRegistry as crate::gateway::GameContextProvider>::context(
            &registry, game_id,
        )
        .await
        .expect("completed stored context");

        assert_eq!(
            context,
            GameContext {
                mode: Mode::Training,
                matchup: Matchup::HumanComputer,
                state: GameState::Completed,
                turn: Side::White,
                white_kind: PlayerKind::Human,
                black_kind: PlayerKind::Computer,
                pending_offer: None,
                offer_blocked_for: None,
            }
        );
        assert!(Policy::check(Action::PostGameAnalysis, &context).is_ok());
    }

    #[tokio::test]
    async fn unavailable_stored_context_fails_closed_before_engine_search() {
        let directory = TempDir::new().expect("temporary data directory");
        let store = Store::open(StoreOptions::new(DataDir::new(directory.path())))
            .await
            .expect("open test store")
            .store;
        let registry = Arc::new(super::SessionRegistry::new(store, Arc::new(TestTime)));
        let engine = FakeEngine::first_legal();
        let gateway = crate::gateway::EngineGateway::new(
            engine.clone(),
            Arc::clone(&registry),
            Arc::clone(&registry),
        );
        let game_id = chess_domain::GameId::from_uuid(uuid::Uuid::from_u128(99));
        let request = SearchRequest::new(
            SearchPosition::Moves {
                start: None,
                moves: Vec::new(),
            },
            SearchLimits::new(std::time::Duration::from_millis(10), None, None)
                .expect("valid test limits"),
        );

        let result = gateway
            .request(
                crate::gateway::EnginePurpose::PostGameAnalysis { game_id },
                request,
            )
            .await;

        assert!(matches!(
            result,
            Err(crate::gateway::GatewayError::Context(_))
        ));
        assert_eq!(engine.search_count(), 0);
        assert_eq!(
            gateway.audit()[0].decision,
            crate::gateway::AuditDecision::Denied("context_unavailable")
        );
    }

    #[tokio::test]
    async fn analysis_latch_acknowledgement_follows_durable_store_update() {
        let directory = TempDir::new().expect("temporary data directory");
        let store = Store::open(StoreOptions::new(DataDir::new(directory.path())))
            .await
            .expect("open test store")
            .store;
        let white = PlayerId::from_uuid(uuid::Uuid::from_u128(201));
        store
            .register_player(NewPlayer {
                id: white,
                name: "latch-white".to_owned(),
                start_category: Category::Novice,
                strict_elo: Category::Novice.baseline(),
                training_elo: Category::Novice.baseline(),
                preferences_json: "{}".to_owned(),
            })
            .await
            .expect("register test player");
        let generated = chess_domain::RosterGen::new(
            chess_domain::RosterSeed::new(204),
            chess_domain::UciEloRange { min: 0, max: 3500 },
        )
        .generate(Category::Novice, 0, 1, &|_| false)
        .expect("generate computer fixture");
        let black = PlayerId::from_uuid(generated[0].uuid);
        store
            .insert_computers(vec![NewComputer::from(&generated[0])])
            .await
            .expect("store computer fixture");
        let time: Arc<dyn TimeSource> = Arc::new(TestTime);
        let service = crate::setup::GameSetupService::new(store.clone(), Arc::clone(&time));
        let game_id = GameId::from_uuid(uuid::Uuid::from_u128(203));
        let prepared = service
            .start(
                GameSetup {
                    game_id,
                    matchup: Matchup::HumanComputer,
                    mode: Mode::Training,
                    white: chess_domain::Seat {
                        player: white,
                        kind: PlayerKind::Human,
                    },
                    black: chess_domain::Seat {
                        player: black,
                        kind: PlayerKind::Computer,
                    },
                    start: StartPosition::Standard,
                    clock: None,
                },
                None,
            )
            .await
            .expect("prepare training game");
        let crate::setup::StartOutcome::Prepared(prepared) = prepared else {
            panic!("new game must be prepared");
        };
        let registry = super::SessionRegistry::new(store.clone(), time);
        registry.create_session(prepared).expect("spawn session");

        let first =
            <super::SessionRegistry as crate::gateway::AnalysisUsedSink>::mark_analysis_used(
                &registry,
                game_id,
                Action::LiveAnalysis,
            )
            .await
            .expect("persist latch before acknowledgement");
        let second =
            <super::SessionRegistry as crate::gateway::AnalysisUsedSink>::mark_analysis_used(
                &registry,
                game_id,
                Action::LiveAnalysis,
            )
            .await
            .expect("repeat latch grant");

        assert!(first);
        assert!(!second);
        assert!(
            store
                .get_game(game_id)
                .await
                .expect("read stored row")
                .analysis_used
        );
    }

    #[tokio::test]
    async fn registry_shutdown_waits_for_every_actor_to_end() {
        let directory = TempDir::new().expect("temporary data directory");
        let store = Store::open(StoreOptions::new(DataDir::new(directory.path())))
            .await
            .expect("open test store")
            .store;
        let registry = super::SessionRegistry::new(store, Arc::new(TestTime));
        // Stands for an actor that has not yet released its Store and journal.
        let running = registry.actors.subscribe();
        let mut stopping = std::pin::pin!(registry.shutdown());
        assert!(
            tokio::time::timeout(std::time::Duration::from_millis(50), &mut stopping)
                .await
                .is_err()
        );
        drop(running);
        stopping.await.expect("shutdown");
    }

    #[tokio::test]
    async fn shutdown_waits_for_mailbox_space_and_persists_suspend_before_release() {
        let directory = TempDir::new().expect("temporary data directory");
        let store = Store::open(StoreOptions::new(DataDir::new(directory.path())))
            .await
            .expect("open test store")
            .store;
        let [white, black] =
            [201_u128, 202].map(|value| PlayerId::from_uuid(uuid::Uuid::from_u128(value)));
        for (id, name) in [(white, "shutdown-white"), (black, "shutdown-black")] {
            store
                .register_player(NewPlayer {
                    id,
                    name: name.to_owned(),
                    start_category: Category::Novice,
                    strict_elo: Category::Novice.baseline(),
                    training_elo: Category::Novice.baseline(),
                    preferences_json: "{}".to_owned(),
                })
                .await
                .expect("register test player");
        }
        let game_id = chess_domain::GameId::from_uuid(uuid::Uuid::from_u128(203));
        let setup = GameSetup {
            game_id,
            matchup: Matchup::HumanHuman,
            mode: Mode::Strict,
            white: Seat {
                player: white,
                kind: PlayerKind::Human,
            },
            black: Seat {
                player: black,
                kind: PlayerKind::Human,
            },
            start: StartPosition::Standard,
            clock: None,
        };
        let service = crate::setup::GameSetupService::new(store.clone(), Arc::new(TestTime));
        let crate::setup::StartOutcome::Prepared(prepared) =
            service.start(setup, None).await.expect("prepare game")
        else {
            panic!("new game should be prepared");
        };
        let registry = super::SessionRegistry::new(store.clone(), Arc::new(TestTime));
        let session = registry
            .create_session(prepared)
            .expect("spawn session actor");

        let slots = session
            .sender
            .reserve_many(super::MAILBOX_CAPACITY)
            .await
            .expect("reserve the actor mailbox capacity");
        let mut stopping = std::pin::pin!(registry.shutdown());
        let wait = super::MAILBOX_SEND_TIMEOUT + std::time::Duration::from_millis(50);
        assert!(tokio::time::timeout(wait, &mut stopping).await.is_err());
        drop(slots);
        tokio::time::timeout(std::time::Duration::from_secs(3), &mut stopping)
            .await
            .expect("shutdown must still reach the actor with a live handle")
            .expect("durably suspend actor");

        assert!(session.sender.is_closed());
        assert_eq!(session.game_snapshot().state(), GameState::Suspended);
        let (writer, recovered) = store
            .journal()
            .expect("journal service")
            .open_for_resume(&store, &game_id)
            .await
            .expect("shutdown released journal lock");
        assert!(writer.is_some());
        assert!(recovered.records.iter().any(|record| matches!(
            &record.payload,
            chess_store::journal::Payload::Suspend(payload)
                if payload.cause == chess_store::journal::format::SuspendCause::Shutdown
        )));
        drop(writer);
    }
}

fn move_check_for_fact(fact: &Fact, game: &Game) -> Option<MoveCheck> {
    let Fact::Move { ply, .. } = fact else {
        return None;
    };
    game.plies()
        .iter()
        .find(|record| record.ply == *ply)
        .map(|record| MoveCheck {
            san: record.san.clone(),
            fen_after: record.fen_after.clone(),
        })
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}
