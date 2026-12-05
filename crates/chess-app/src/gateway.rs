//! DD-APP-11: the checked choke point for game-scoped engine searches.

use std::collections::{HashMap, VecDeque};
use std::future::Future;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use chess_domain::{
    Action, Actor, Denied, Game, GameContext, GameId, Personality, Policy, Stamp, error_pick_seed,
};
use chess_engine::{
    AnalysisPriority, ComputerKey, Engine, EngineError, EngineHandle, EnginePersonality,
    EnginePool, GameKey, PINNED_UCI_ELO_RANGE, Score, SearchLimits, SearchPosition, SearchRequest,
    SearchResult, UciMove, clock_budget, select_move,
};
use chess_rules::{Move, Position, Side};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)] // Purpose arms are integrated by the session/analysis slices of App A.
pub(crate) enum EnginePurpose {
    ComputerMove { game_id: GameId, side: Side },
    ComputerDrawDecision { game_id: GameId, side: Side },
    LiveAnalysis { game_id: GameId },
    WhatIf { game_id: GameId },
    PostGameAnalysis { game_id: GameId },
    BackgroundAnalysis { game_id: GameId },
    FreeAnalysis,
    Calibration,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CancelMode {
    PlayBest,
    Discard,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DrawDecision {
    Accept,
    Decline,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub(crate) enum ContextError {
    #[error("the game context is unavailable")]
    Unavailable,
    /// The store was busy or unavailable; a caller that may wait can retry (SDD 11.9 C6).
    #[error("the game context is temporarily unavailable")]
    Transient,
}

#[derive(Debug, Error)]
pub(crate) enum GatewayError {
    #[error(transparent)]
    Context(#[from] ContextError),
    #[error(transparent)]
    Session(#[from] crate::session::SessionError),
    #[error(transparent)]
    Denied(#[from] Denied),
    #[error(transparent)]
    Engine(#[from] EngineError),
}

const AUDIT_CAPACITY: usize = 1024;

#[derive(Debug, Clone, Copy)]
struct ActiveProfile {
    max_think: Option<Duration>,
}

struct PlannedComputerMove {
    request: SearchRequest,
    personality: EnginePersonality,
}

fn plan_computer_move(
    game_id: GameId,
    game: &Game,
    stored_personality: &Personality,
    active_profile: ActiveProfile,
    stamp: Stamp,
    updates: Option<tokio::sync::mpsc::Sender<chess_engine::SearchInfo>>,
) -> Result<PlannedComputerMove, EngineError> {
    let mut personality = crate::convert::personality_to_engine(stored_personality)
        .map_err(|_| EngineError::BadOutput)?;
    if let Some(elo) = personality.uci_elo.as_mut() {
        *elo = (*elo).clamp(PINNED_UCI_ELO_RANGE.min, PINNED_UCI_ELO_RANGE.max);
    }
    let view = game.view(stamp);
    let remaining_ms = match game.turn() {
        Side::White => view.clocks.white_ms,
        Side::Black => view.clocks.black_ms,
    };
    let clock_cap = remaining_ms.map(|remaining| {
        let increment = game
            .setup()
            .clock
            .map_or(0, chess_domain::ClockSpec::increment_ms);
        clock_budget(
            Duration::from_millis(remaining),
            Duration::from_millis(increment),
            view.ply,
        )
    });
    let limits = SearchLimits::for_move(&personality, active_profile.max_think, clock_cap)?;
    let moves = game
        .plies()
        .iter()
        .map(|ply| UciMove::parse(&ply.uci()))
        .collect::<Result<Vec<_>, _>>()?;
    let mut request = SearchRequest::new(
        SearchPosition::Moves {
            start: game.setup().start.fen().cloned(),
            moves,
        },
        limits,
    );
    request.seed = error_pick_seed(game_id, view.ply);
    request.new_game = view.ply == 0;
    request.updates = updates;
    Ok(PlannedComputerMove {
        request,
        personality,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AuditDecision {
    Allowed,
    Denied(&'static str),
    EngineFailure,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct AuditEntry {
    pub(crate) seq: u64,
    pub(crate) purpose: &'static str,
    pub(crate) game_id: Option<GameId>,
    pub(crate) decision: AuditDecision,
    pub(crate) time_unix_ms: u128,
}

#[derive(Default)]
struct AuditLog {
    next_seq: u64,
    entries: VecDeque<AuditEntry>,
}

impl AuditLog {
    fn append(&mut self, purpose: EnginePurpose, decision: AuditDecision) -> u64 {
        let seq = self.next_seq;
        let entry = AuditEntry {
            seq,
            purpose: purpose.tag(),
            game_id: purpose.game_id(),
            decision,
            time_unix_ms: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis(),
        };
        self.next_seq = self.next_seq.saturating_add(1);
        self.entries.push_back(entry);
        if !cfg!(any(test, feature = "test-support")) && self.entries.len() > AUDIT_CAPACITY {
            self.entries.pop_front();
        }
        seq
    }

    fn mark_engine_failure(&mut self, seq: u64) {
        if let Some(entry) = self.entries.iter_mut().find(|entry| entry.seq == seq) {
            entry.decision = AuditDecision::EngineFailure;
        }
    }
}

fn lock_audit(log: &Mutex<AuditLog>) -> MutexGuard<'_, AuditLog> {
    log.lock().unwrap_or_else(PoisonError::into_inner)
}

fn lock_active<H>(
    active: &Mutex<HashMap<(Option<GameId>, u64), H>>,
) -> MutexGuard<'_, HashMap<(Option<GameId>, u64), H>> {
    active.lock().unwrap_or_else(PoisonError::into_inner)
}

struct SearchRegistration<'a, H> {
    active: &'a Mutex<HashMap<(Option<GameId>, u64), H>>,
    key: (Option<GameId>, u64),
}

impl<H> Drop for SearchRegistration<'_, H> {
    fn drop(&mut self) {
        lock_active(self.active).remove(&self.key);
    }
}

/// Implemented by SessionRegistry. Context lookup is inside the gateway so callers cannot
/// supply policy state that differs from the live game.
pub(crate) trait GameContextProvider: Send + Sync {
    fn context(
        &self,
        game_id: GameId,
    ) -> impl Future<Output = Result<GameContext, ContextError>> + Send;
}

pub(crate) trait LiveGameProvider: Send + Sync {
    fn live_game(&self, game_id: GameId) -> Option<Game>;
}

pub(crate) trait AnalysisUsedSink: Send + Sync {
    fn mark_analysis_used(
        &self,
        game_id: GameId,
        action: Action,
    ) -> impl Future<Output = Result<bool, GatewayError>> + Send;
}

pub(crate) trait EngineFactory: Send + Sync {
    type Handle: Engine + Clone;

    fn computer_side(
        &self,
        game_id: GameId,
        side: Side,
        personality: EnginePersonality,
    ) -> Result<Self::Handle, EngineError>;

    fn analysis(&self, priority: AnalysisPriority) -> Result<Self::Handle, EngineError>;

    /// The engine's own name from the handshake of the instance behind `handle`. When it has
    /// had no handshake, the process is started and the handshake completed. No position and no
    /// search are sent (SDD 11.9 C7, ruling 2).
    fn version(
        &self,
        handle: &Self::Handle,
    ) -> impl Future<Output = Result<String, EngineError>> + Send;
}

impl EngineFactory for EnginePool {
    type Handle = EngineHandle;

    fn computer_side(
        &self,
        game_id: GameId,
        side: Side,
        personality: EnginePersonality,
    ) -> Result<Self::Handle, EngineError> {
        self.computer_side(
            ComputerKey {
                game: GameKey(game_id.as_uuid().as_u128()),
                side,
            },
            personality,
        )
    }

    fn analysis(&self, priority: AnalysisPriority) -> Result<Self::Handle, EngineError> {
        self.analysis(priority)
    }

    async fn version(&self, handle: &Self::Handle) -> Result<String, EngineError> {
        let report = match handle.handshake_report().await {
            Some(report) => report,
            None => {
                handle.warm().await?;
                handle
                    .handshake_report()
                    .await
                    .ok_or(EngineError::BadOutput)?
            }
        };
        // No version is invented when the engine names none.
        report
            .info
            .id_name
            .filter(|name| !name.is_empty())
            .ok_or(EngineError::BadOutput)
    }
}

pub(crate) struct EngineGateway<F: EngineFactory, P, A: AnalysisUsedSink> {
    engines: F,
    context_provider: P,
    analysis_used: A,
    audit: Mutex<AuditLog>,
    active: Mutex<HashMap<(Option<GameId>, u64), F::Handle>>,
}

impl<F, P, A> EngineGateway<F, P, A>
where
    F: EngineFactory,
    P: GameContextProvider + LiveGameProvider,
    A: AnalysisUsedSink,
{
    pub(crate) fn new(engines: F, context_provider: P, analysis_used: A) -> Self {
        Self {
            engines,
            context_provider,
            analysis_used,
            audit: Mutex::new(AuditLog::default()),
            active: Mutex::new(HashMap::new()),
        }
    }

    /// Check domain policy before contacting the engine and record the decision first.
    /// Request planning and lane selection are supplied by the Core integration.
    pub(crate) async fn request(
        &self,
        purpose: EnginePurpose,
        request: SearchRequest,
    ) -> Result<SearchResult, GatewayError> {
        self.request_with_id(purpose, request, None).await
    }

    /// Authorizes a background search and returns it before contacting the engine. The worker
    /// can drain the context lookup on shutdown and still drop a search already in progress.
    pub(crate) async fn prepare_background_analysis(
        &self,
        game_id: GameId,
        request: SearchRequest,
    ) -> Result<impl Future<Output = Result<SearchResult, GatewayError>> + Send + '_, GatewayError>
    {
        self.prepare_request(EnginePurpose::BackgroundAnalysis { game_id }, request, None)
            .await
    }

    async fn request_with_id(
        &self,
        purpose: EnginePurpose,
        request: SearchRequest,
        search_id: Option<u64>,
    ) -> Result<SearchResult, GatewayError> {
        self.prepare_request(purpose, request, search_id)
            .await?
            .await
    }

    async fn prepare_request(
        &self,
        purpose: EnginePurpose,
        request: SearchRequest,
        search_id: Option<u64>,
    ) -> Result<impl Future<Output = Result<SearchResult, GatewayError>> + Send + '_, GatewayError>
    {
        let context = if let Some((game_id, action)) = policy_action(purpose) {
            let context = match self.context_provider.context(game_id).await {
                Ok(context) => context,
                Err(error) => {
                    lock_audit(&self.audit)
                        .append(purpose, AuditDecision::Denied("context_unavailable"));
                    return Err(error.into());
                }
            };
            if let Err(denied) = Policy::check(action, &context) {
                lock_audit(&self.audit)
                    .append(purpose, AuditDecision::Denied(denied.reason.as_str()));
                return Err(denied.into());
            }
            Some(context)
        } else {
            None
        };
        Ok(self.search_authorized(purpose, request, search_id, context))
    }

    async fn search_authorized(
        &self,
        purpose: EnginePurpose,
        request: SearchRequest,
        search_id: Option<u64>,
        context: Option<GameContext>,
    ) -> Result<SearchResult, GatewayError> {
        let priority = priority_for(purpose);
        let engine = match purpose {
            EnginePurpose::ComputerMove { .. } | EnginePurpose::ComputerDrawDecision { .. } => {
                return Err(EngineError::InvalidRequest {
                    reason: "computer requests require profile-backed planning",
                }
                .into());
            }
            _ => match self.engines.analysis(priority) {
                Ok(engine) => engine,
                Err(error) => {
                    lock_audit(&self.audit).append(purpose, AuditDecision::EngineFailure);
                    return Err(error.into());
                }
            },
        };
        if let (Some(game_id), Some(context)) = (purpose.game_id(), context)
            && context.mode == chess_domain::Mode::Training
            && !context.state.is_finished()
            && let Some(action) = analysis_action(purpose)
        {
            if let Err(error) = self.analysis_used.mark_analysis_used(game_id, action).await {
                let reason = match error {
                    GatewayError::Denied(_) => "analysis_grant_denied",
                    _ => "analysis_latch_unavailable",
                };
                lock_audit(&self.audit).append(purpose, AuditDecision::Denied(reason));
                return Err(error);
            }
        }
        let seq = lock_audit(&self.audit).append(purpose, AuditDecision::Allowed);
        let _registration = if let Some(search_id) = search_id {
            let key = (purpose.game_id(), search_id);
            lock_active(&self.active).insert(key, engine.clone());
            Some(SearchRegistration {
                active: &self.active,
                key,
            })
        } else {
            None
        };
        match engine.search(request.clone()).await {
            Ok(result) => match validate_and_normalize(&request.position, result) {
                Ok(result) => Ok(result),
                Err(error) => {
                    lock_audit(&self.audit).mark_engine_failure(seq);
                    Err(error.into())
                }
            },
            Err(error @ EngineError::Preempted { .. }) => Err(error.into()),
            Err(error) => {
                lock_audit(&self.audit).mark_engine_failure(seq);
                Err(error.into())
            }
        }
    }

    /// The version text stored with each evaluation (SDD 11.9 C7). It names no game and starts
    /// no search, so it is not a policy-checked purpose and writes no audit entry.
    pub(crate) async fn analysis_engine_version(&self) -> Result<String, GatewayError> {
        let engine = self.engines.analysis(AnalysisPriority::Background)?;
        Ok(self.engines.version(&engine).await?)
    }

    pub(crate) fn audit(&self) -> Vec<AuditEntry> {
        lock_audit(&self.audit).entries.iter().copied().collect()
    }

    pub(crate) fn cancel(
        &self,
        game_id: Option<GameId>,
        search_id: u64,
        _mode: CancelMode,
    ) -> bool {
        let engine = lock_active(&self.active)
            .get(&(game_id, search_id))
            .cloned();
        if let Some(engine) = engine {
            engine.stop();
            true
        } else {
            false
        }
    }

    async fn computer_move(
        &self,
        game_id: GameId,
        search_id: u64,
        side: Side,
        personality: &Personality,
        active_profile: ActiveProfile,
        stamp: Stamp,
    ) -> Result<chess_engine::MoveChoice, GatewayError> {
        let purpose = EnginePurpose::ComputerMove { game_id, side };
        let context = match self.context_provider.context(game_id).await {
            Ok(context) => context,
            Err(error) => {
                lock_audit(&self.audit)
                    .append(purpose, AuditDecision::Denied("context_unavailable"));
                return Err(error.into());
            }
        };
        if let Err(denied) = Policy::check(
            Action::MakeMove {
                by: side,
                actor: Actor::Engine,
            },
            &context,
        ) {
            lock_audit(&self.audit).append(purpose, AuditDecision::Denied(denied.reason.as_str()));
            return Err(denied.into());
        }
        let game = self
            .context_provider
            .live_game(game_id)
            .ok_or(GatewayError::Context(ContextError::Unavailable))?;
        let planned = plan_computer_move(game_id, &game, personality, active_profile, stamp, None)?;
        let engine = match self
            .engines
            .computer_side(game_id, side, planned.personality.clone())
        {
            Ok(engine) => engine,
            Err(error) => {
                lock_audit(&self.audit).append(purpose, AuditDecision::EngineFailure);
                return Err(error.into());
            }
        };
        let seq = lock_audit(&self.audit).append(purpose, AuditDecision::Allowed);
        lock_active(&self.active).insert((Some(game_id), search_id), engine.clone());
        let _registration = SearchRegistration {
            active: &self.active,
            key: (Some(game_id), search_id),
        };
        let choice = match select_move(&engine, planned.request.clone(), &planned.personality).await
        {
            Ok(choice) => choice,
            Err(error) => {
                lock_audit(&self.audit).mark_engine_failure(seq);
                return Err(error.into());
            }
        };
        let mut result = match validate_and_normalize(&planned.request.position, choice.result) {
            Ok(result) => result,
            Err(error) => {
                lock_audit(&self.audit).mark_engine_failure(seq);
                return Err(error.into());
            }
        };
        let position = match position_for(&planned.request.position) {
            Ok(position) => position,
            Err(error) => {
                lock_audit(&self.audit).mark_engine_failure(seq);
                return Err(error);
            }
        };
        if !matches!(
            Move::from_uci(choice.mv.as_str()),
            Ok(selected) if position.is_legal(selected)
        ) {
            lock_audit(&self.audit).mark_engine_failure(seq);
            return Err(GatewayError::Engine(EngineError::BadOutput));
        }
        result.best = choice.mv.clone();
        Ok(chess_engine::MoveChoice {
            mv: choice.mv,
            kind: choice.kind,
            result,
        })
    }

    async fn computer_draw_decision(
        &self,
        game_id: GameId,
        search_id: u64,
        side: Side,
        personality: &Personality,
        active_profile: ActiveProfile,
        stamp: Stamp,
    ) -> Result<DrawDecision, GatewayError> {
        let purpose = EnginePurpose::ComputerDrawDecision { game_id, side };
        let context = match self.context_provider.context(game_id).await {
            Ok(context) => context,
            Err(error) => {
                lock_audit(&self.audit)
                    .append(purpose, AuditDecision::Denied("context_unavailable"));
                return Err(error.into());
            }
        };
        if let Err(denied) = Policy::check(
            Action::RespondDraw {
                by: side,
                actor: Actor::Engine,
            },
            &context,
        ) {
            lock_audit(&self.audit).append(purpose, AuditDecision::Denied(denied.reason.as_str()));
            return Err(denied.into());
        }
        let game = self
            .context_provider
            .live_game(game_id)
            .ok_or(GatewayError::Context(ContextError::Unavailable))?;
        let mut planned =
            plan_computer_move(game_id, &game, personality, active_profile, stamp, None)?;
        planned.request.seed = 0;
        planned.request.multipv = 1;
        let engine = match self
            .engines
            .computer_side(game_id, side, planned.personality)
        {
            Ok(engine) => engine,
            Err(error) => {
                lock_audit(&self.audit).append(purpose, AuditDecision::EngineFailure);
                return Err(error.into());
            }
        };
        let seq = lock_audit(&self.audit).append(purpose, AuditDecision::Allowed);
        let key = (Some(game_id), search_id);
        lock_active(&self.active).insert(key, engine.clone());
        let _registration = SearchRegistration {
            active: &self.active,
            key,
        };
        let result = match engine.search(planned.request.clone()).await {
            Ok(result) => match validate_and_normalize(&planned.request.position, result) {
                Ok(result) => result,
                Err(error) => {
                    lock_audit(&self.audit).mark_engine_failure(seq);
                    return Err(error.into());
                }
            },
            Err(error) => {
                lock_audit(&self.audit).mark_engine_failure(seq);
                return Err(error.into());
            }
        };
        Ok(draw_decision(result.score, side))
    }
}

fn draw_decision(score_white: Score, computer_side: Side) -> DrawDecision {
    let computer_score = match (score_white, computer_side) {
        (Score::Cp(value), Side::White) | (Score::Mate(value), Side::White) => value,
        (Score::Cp(value), Side::Black) | (Score::Mate(value), Side::Black) => {
            value.saturating_neg()
        }
    };
    if computer_score <= 0 {
        DrawDecision::Accept
    } else {
        DrawDecision::Decline
    }
}

fn position_for(position: &SearchPosition) -> Result<Position, GatewayError> {
    match position {
        SearchPosition::Fen(fen) => Ok(Position::from_fen(fen)),
        SearchPosition::Moves { start, moves } => {
            let mut position = start
                .as_ref()
                .map(Position::from_fen)
                .unwrap_or_else(Position::standard);
            for uci in moves {
                let mv = Move::from_uci(uci.as_str())
                    .map_err(|_| GatewayError::Engine(EngineError::BadOutput))?;
                position = position
                    .play(mv)
                    .map_err(|_| GatewayError::Engine(EngineError::BadOutput))?;
            }
            Ok(position)
        }
    }
}

fn validate_and_normalize(
    searched: &SearchPosition,
    mut result: SearchResult,
) -> Result<SearchResult, EngineError> {
    let mut position = match searched {
        SearchPosition::Fen(fen) => Position::from_fen(fen),
        SearchPosition::Moves { start, .. } => start
            .as_ref()
            .map(Position::from_fen)
            .unwrap_or_else(Position::standard),
    };
    if let SearchPosition::Moves { moves, .. } = searched {
        for uci in moves {
            position = position
                .play(Move::from_uci(uci.as_str()).map_err(|_| EngineError::BadOutput)?)
                .map_err(|_| EngineError::BadOutput)?;
        }
    }
    let validate_pv = |line: &[chess_engine::UciMove]| -> Result<(), EngineError> {
        let mut line_position = position.clone();
        for uci in line {
            line_position = line_position
                .play(Move::from_uci(uci.as_str()).map_err(|_| EngineError::BadOutput)?)
                .map_err(|_| EngineError::BadOutput)?;
        }
        Ok(())
    };
    validate_pv(std::slice::from_ref(&result.best))?;
    validate_pv(&result.pv)?;
    for line in &result.lines {
        validate_pv(&line.pv)?;
    }
    let white_to_move = position.turn() == Side::White;
    let normalize = |score: Score| match score {
        Score::Cp(value) if white_to_move => Score::Cp(value),
        Score::Cp(value) => Score::Cp(value.saturating_neg()),
        Score::Mate(value) if white_to_move => Score::Mate(value),
        Score::Mate(value) => Score::Mate(value.saturating_neg()),
    };
    result.score = normalize(result.score);
    for line in &mut result.lines {
        line.score = normalize(line.score);
    }
    Ok(result)
}

impl EnginePurpose {
    fn tag(self) -> &'static str {
        match self {
            Self::ComputerMove { .. } => "computer_move",
            Self::ComputerDrawDecision { .. } => "computer_draw_decision",
            Self::LiveAnalysis { .. } => "live_analysis",
            Self::WhatIf { .. } => "what_if",
            Self::PostGameAnalysis { .. } => "post_game_analysis",
            Self::BackgroundAnalysis { .. } => "background_analysis",
            Self::FreeAnalysis => "free_analysis",
            Self::Calibration => "calibration",
        }
    }

    fn game_id(self) -> Option<GameId> {
        match self {
            Self::ComputerMove { game_id, .. }
            | Self::ComputerDrawDecision { game_id, .. }
            | Self::LiveAnalysis { game_id }
            | Self::WhatIf { game_id }
            | Self::PostGameAnalysis { game_id }
            | Self::BackgroundAnalysis { game_id } => Some(game_id),
            Self::FreeAnalysis => None,
            Self::Calibration => None,
        }
    }
}

fn priority_for(purpose: EnginePurpose) -> AnalysisPriority {
    match purpose {
        EnginePurpose::BackgroundAnalysis { .. } => AnalysisPriority::Background,
        _ => AnalysisPriority::Interactive,
    }
}

fn policy_action(purpose: EnginePurpose) -> Option<(GameId, Action)> {
    match purpose {
        EnginePurpose::ComputerMove { game_id, side } => Some((
            game_id,
            Action::MakeMove {
                by: side,
                actor: Actor::Engine,
            },
        )),
        EnginePurpose::ComputerDrawDecision { game_id, side } => Some((
            game_id,
            Action::RespondDraw {
                by: side,
                actor: Actor::Engine,
            },
        )),
        EnginePurpose::LiveAnalysis { game_id } => Some((game_id, Action::LiveAnalysis)),
        EnginePurpose::WhatIf { game_id } => Some((game_id, Action::WhatIf)),
        EnginePurpose::PostGameAnalysis { game_id }
        | EnginePurpose::BackgroundAnalysis { game_id } => {
            Some((game_id, Action::PostGameAnalysis))
        }
        EnginePurpose::FreeAnalysis | EnginePurpose::Calibration => None,
    }
}

fn analysis_action(purpose: EnginePurpose) -> Option<Action> {
    match purpose {
        EnginePurpose::LiveAnalysis { .. } => Some(Action::LiveAnalysis),
        EnginePurpose::WhatIf { .. } => Some(Action::WhatIf),
        _ => None,
    }
}

#[cfg(all(test, feature = "test-support"))]
mod tests {
    use super::*;
    use chess_domain::{
        GameCommand, GameSetup, GameState, Matchup, Mode, MonoMs, PlayerId, PlayerKind, Seat,
        StartPosition, WallMs,
    };
    use chess_engine::{
        FakeBehavior, FakeEngine, FakeReply, PvLine, SearchLimits, SearchPosition, UciMove,
    };
    use chess_store::StoreError;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    impl EngineFactory for FakeEngine {
        type Handle = FakeEngine;

        fn computer_side(
            &self,
            _game_id: GameId,
            _side: Side,
            _personality: EnginePersonality,
        ) -> Result<Self::Handle, EngineError> {
            Ok(self.clone())
        }

        fn analysis(&self, _priority: AnalysisPriority) -> Result<Self::Handle, EngineError> {
            Ok(self.clone())
        }

        async fn version(&self, _handle: &Self::Handle) -> Result<String, EngineError> {
            Ok("FakeEngine".to_owned())
        }
    }

    #[derive(Clone)]
    struct AcquisitionFailureFactory {
        engine: FakeEngine,
        analysis_calls: Arc<AtomicUsize>,
        computer_calls: Arc<AtomicUsize>,
    }

    impl EngineFactory for AcquisitionFailureFactory {
        type Handle = FakeEngine;

        fn computer_side(
            &self,
            _game_id: GameId,
            _side: Side,
            _personality: EnginePersonality,
        ) -> Result<Self::Handle, EngineError> {
            self.computer_calls.fetch_add(1, Ordering::Relaxed);
            Err(EngineError::SpawnFailed)
        }

        fn analysis(&self, _priority: AnalysisPriority) -> Result<Self::Handle, EngineError> {
            self.analysis_calls.fetch_add(1, Ordering::Relaxed);
            Err(EngineError::SpawnFailed)
        }

        async fn version(&self, _handle: &Self::Handle) -> Result<String, EngineError> {
            Err(EngineError::SpawnFailed)
        }
    }

    impl AcquisitionFailureFactory {
        fn new(engine: FakeEngine) -> Self {
            Self {
                engine,
                analysis_calls: Arc::new(AtomicUsize::new(0)),
                computer_calls: Arc::new(AtomicUsize::new(0)),
            }
        }
    }

    struct NoopAnalysisSink;

    impl AnalysisUsedSink for NoopAnalysisSink {
        async fn mark_analysis_used(
            &self,
            _game_id: GameId,
            _action: Action,
        ) -> Result<bool, GatewayError> {
            Ok(false)
        }
    }

    struct CountingAnalysisSink(Arc<AtomicUsize>);

    impl AnalysisUsedSink for CountingAnalysisSink {
        async fn mark_analysis_used(
            &self,
            _game_id: GameId,
            _action: Action,
        ) -> Result<bool, GatewayError> {
            self.0.fetch_add(1, Ordering::Relaxed);
            Ok(true)
        }
    }

    struct FailingAnalysisSink;

    impl AnalysisUsedSink for FailingAnalysisSink {
        async fn mark_analysis_used(
            &self,
            _game_id: GameId,
            _action: Action,
        ) -> Result<bool, GatewayError> {
            Err(crate::session::SessionError::Store(StoreError::InvariantViolated).into())
        }
    }
    use std::time::Duration;

    struct StaticContext(GameContext);

    impl GameContextProvider for StaticContext {
        async fn context(&self, _game_id: GameId) -> Result<GameContext, ContextError> {
            Ok(self.0)
        }
    }

    impl LiveGameProvider for StaticContext {
        fn live_game(&self, _game_id: GameId) -> Option<Game> {
            None
        }
    }

    struct StaticLiveGame {
        context: GameContext,
        game: Game,
    }

    impl GameContextProvider for StaticLiveGame {
        async fn context(&self, _game_id: GameId) -> Result<GameContext, ContextError> {
            Ok(self.context)
        }
    }

    impl LiveGameProvider for StaticLiveGame {
        fn live_game(&self, _game_id: GameId) -> Option<Game> {
            Some(self.game.clone())
        }
    }

    struct CountingContext {
        context: GameContext,
        calls: Arc<AtomicUsize>,
    }

    impl GameContextProvider for CountingContext {
        async fn context(&self, _game_id: GameId) -> Result<GameContext, ContextError> {
            self.calls.fetch_add(1, Ordering::Relaxed);
            Ok(self.context)
        }
    }

    impl LiveGameProvider for CountingContext {
        fn live_game(&self, _game_id: GameId) -> Option<Game> {
            None
        }
    }

    fn strict_human_context() -> GameContext {
        GameContext {
            mode: Mode::Strict,
            matchup: Matchup::HumanComputer,
            state: GameState::AwaitingMove,
            turn: Side::White,
            white_kind: PlayerKind::Human,
            black_kind: PlayerKind::Computer,
            pending_offer: None,
            offer_blocked_for: None,
        }
    }

    fn training_human_context() -> GameContext {
        GameContext {
            mode: Mode::Training,
            matchup: Matchup::HumanComputer,
            state: GameState::AwaitingMove,
            turn: Side::White,
            white_kind: PlayerKind::Human,
            black_kind: PlayerKind::Computer,
            pending_offer: None,
            offer_blocked_for: None,
        }
    }

    #[test]
    fn ut_app_05_engine_purposes_map_to_the_specified_policy_actions() {
        let game_id = GameId::from_uuid(uuid::Uuid::from_u128(505));
        let cases = [
            (
                EnginePurpose::ComputerMove {
                    game_id,
                    side: Side::White,
                },
                Some((
                    game_id,
                    Action::MakeMove {
                        by: Side::White,
                        actor: Actor::Engine,
                    },
                )),
            ),
            (
                EnginePurpose::ComputerDrawDecision {
                    game_id,
                    side: Side::Black,
                },
                Some((
                    game_id,
                    Action::RespondDraw {
                        by: Side::Black,
                        actor: Actor::Engine,
                    },
                )),
            ),
            (
                EnginePurpose::LiveAnalysis { game_id },
                Some((game_id, Action::LiveAnalysis)),
            ),
            (
                EnginePurpose::WhatIf { game_id },
                Some((game_id, Action::WhatIf)),
            ),
            (
                EnginePurpose::PostGameAnalysis { game_id },
                Some((game_id, Action::PostGameAnalysis)),
            ),
            (
                EnginePurpose::BackgroundAnalysis { game_id },
                Some((game_id, Action::PostGameAnalysis)),
            ),
            (EnginePurpose::FreeAnalysis, None),
            (EnginePurpose::Calibration, None),
        ];

        for (purpose, expected) in cases {
            assert_eq!(policy_action(purpose), expected, "purpose: {purpose:?}");
        }
    }

    #[test]
    fn ut_app_05_mapped_policy_outcomes_match_the_architecture_table() {
        let modes = [Mode::Training, Mode::Strict];
        let matchups = [
            Matchup::HumanHuman,
            Matchup::HumanComputer,
            Matchup::ComputerComputer,
        ];
        let states = [
            GameState::AwaitingMove,
            GameState::EngineThinking,
            GameState::EngineError,
            GameState::DrawOffered,
            GameState::Paused,
            GameState::Suspended,
            GameState::Completed,
            GameState::Finalized,
            GameState::Aborted,
            GameState::Voided,
        ];
        let sides = [Side::White, Side::Black];

        for mode in modes {
            for matchup in matchups {
                let (white_kind, black_kind) = match matchup {
                    Matchup::HumanHuman => (PlayerKind::Human, PlayerKind::Human),
                    Matchup::HumanComputer => (PlayerKind::Human, PlayerKind::Computer),
                    Matchup::ComputerComputer => (PlayerKind::Computer, PlayerKind::Computer),
                };
                for state in states {
                    for turn in sides {
                        let context = GameContext {
                            mode,
                            matchup,
                            state,
                            turn,
                            white_kind,
                            black_kind,
                            pending_offer: None,
                            offer_blocked_for: None,
                        };
                        let human_turn = match turn {
                            Side::White => white_kind == PlayerKind::Human,
                            Side::Black => black_kind == PlayerKind::Human,
                        };
                        let finished = matches!(
                            state,
                            GameState::Completed
                                | GameState::Finalized
                                | GameState::Aborted
                                | GameState::Voided
                        );
                        let analysis_cases = [
                            (
                                EnginePurpose::LiveAnalysis {
                                    game_id: GameId::from_uuid(uuid::Uuid::from_u128(506)),
                                },
                                mode == Mode::Training
                                    && state == GameState::AwaitingMove
                                    && human_turn,
                            ),
                            (
                                EnginePurpose::WhatIf {
                                    game_id: GameId::from_uuid(uuid::Uuid::from_u128(507)),
                                },
                                finished
                                    || (mode == Mode::Training
                                        && state == GameState::AwaitingMove
                                        && human_turn),
                            ),
                            (
                                EnginePurpose::PostGameAnalysis {
                                    game_id: GameId::from_uuid(uuid::Uuid::from_u128(508)),
                                },
                                finished,
                            ),
                            (
                                EnginePurpose::BackgroundAnalysis {
                                    game_id: GameId::from_uuid(uuid::Uuid::from_u128(511)),
                                },
                                finished,
                            ),
                        ];
                        for (purpose, expected_allowed) in analysis_cases {
                            let (_, action) =
                                policy_action(purpose).expect("stored-game purpose maps");
                            assert_eq!(
                                Policy::check(action, &context).is_ok(),
                                expected_allowed,
                                "purpose={purpose:?}, mode={mode:?}, matchup={matchup:?}, state={state:?}, turn={turn:?}"
                            );
                        }

                        for side in sides {
                            let computer_side = match side {
                                Side::White => white_kind == PlayerKind::Computer,
                                Side::Black => black_kind == PlayerKind::Computer,
                            };
                            let move_context = GameContext {
                                turn: side,
                                ..context
                            };
                            let move_purpose = EnginePurpose::ComputerMove {
                                game_id: GameId::from_uuid(uuid::Uuid::from_u128(509)),
                                side,
                            };
                            let (_, move_action) =
                                policy_action(move_purpose).expect("computer move maps");
                            assert_eq!(
                                Policy::check(move_action, &move_context).is_ok(),
                                computer_side && state == GameState::EngineThinking,
                                "computer move mode={mode:?}, matchup={matchup:?}, state={state:?}, side={side:?}"
                            );

                            let draw_context = GameContext {
                                state,
                                turn: side,
                                pending_offer: Some(side.other()),
                                ..context
                            };
                            let draw_purpose = EnginePurpose::ComputerDrawDecision {
                                game_id: GameId::from_uuid(uuid::Uuid::from_u128(510)),
                                side,
                            };
                            let (_, draw_action) =
                                policy_action(draw_purpose).expect("draw decision maps");
                            // Architecture §4.4 allows a computer draw response only in h-c;
                            // c-c cannot offer or answer a draw.
                            let expected_draw_allowed = matchup == Matchup::HumanComputer
                                && computer_side
                                && state == GameState::DrawOffered;
                            assert_eq!(
                                Policy::check(draw_action, &draw_context).is_ok(),
                                expected_draw_allowed,
                                "computer draw mode={mode:?}, matchup={matchup:?}, state={state:?}, side={side:?}"
                            );
                        }
                    }
                }
            }
        }
    }

    #[tokio::test]
    async fn strict_live_analysis_is_denied_before_engine_search() {
        let engine = FakeEngine::first_legal();
        let writes = Arc::new(AtomicUsize::new(0));
        let gateway = EngineGateway::new(
            engine.clone(),
            StaticContext(strict_human_context()),
            CountingAnalysisSink(Arc::clone(&writes)),
        );
        let request = SearchRequest::new(
            SearchPosition::Moves {
                start: None,
                moves: Vec::new(),
            },
            SearchLimits::new(Duration::from_millis(10), None, None)
                .expect("valid test search limits"),
        );

        let result = gateway
            .request(
                EnginePurpose::LiveAnalysis {
                    game_id: GameId::from_uuid(uuid::Uuid::from_u128(1)),
                },
                request,
            )
            .await;

        assert!(matches!(result, Err(GatewayError::Denied(_))));
        assert_eq!(engine.search_count(), 0);
        let audit = gateway.audit();
        assert_eq!(audit.len(), 1);
        assert_eq!(audit[0].seq, 0);
        assert_eq!(audit[0].purpose, "live_analysis");
        assert_eq!(
            audit[0].game_id,
            Some(GameId::from_uuid(uuid::Uuid::from_u128(1)))
        );
        assert_eq!(audit[0].decision, AuditDecision::Denied("strict_mode"));
        assert!(audit[0].time_unix_ms > 0);
        assert_eq!(writes.load(Ordering::Relaxed), 0);
    }

    #[tokio::test]
    async fn engine_failure_updates_the_audit_outcome() {
        let engine = FakeEngine::new(FakeBehavior::Crash);
        let gateway = EngineGateway::new(
            engine,
            StaticContext(strict_human_context()),
            NoopAnalysisSink,
        );
        let request = SearchRequest::new(
            SearchPosition::Moves {
                start: None,
                moves: Vec::new(),
            },
            SearchLimits::new(Duration::from_millis(10), None, None)
                .expect("valid test search limits"),
        );

        let result = gateway.request(EnginePurpose::FreeAnalysis, request).await;

        assert!(matches!(result, Err(GatewayError::Engine(_))));
        assert_eq!(gateway.audit()[0].decision, AuditDecision::EngineFailure);
    }

    #[tokio::test]
    async fn analysis_engine_acquisition_failure_is_audited_without_search() {
        let factory = AcquisitionFailureFactory::new(FakeEngine::first_legal());
        let factory_probe = factory.clone();
        let calls = Arc::clone(&factory.analysis_calls);
        let gateway = EngineGateway::new(
            factory,
            StaticContext(strict_human_context()),
            NoopAnalysisSink,
        );

        let result = gateway
            .request(EnginePurpose::FreeAnalysis, test_request())
            .await;

        assert!(matches!(
            result,
            Err(GatewayError::Engine(EngineError::SpawnFailed))
        ));
        assert_eq!(calls.load(Ordering::Relaxed), 1);
        assert_eq!(factory_probe.engine.search_count(), 0);
        let audit = gateway.audit();
        assert_eq!(audit.len(), 1);
        assert_eq!(audit[0].purpose, "free_analysis");
        assert_eq!(audit[0].decision, AuditDecision::EngineFailure);
    }

    #[tokio::test]
    async fn strict_live_analysis_denies_with_a_one_handler_old_context_snapshot() {
        // A snapshot one completed handler behind remains Strict and in progress; policy must
        // deny live analysis before the engine is touched.
        let calls = Arc::new(AtomicUsize::new(0));
        let engine = FakeEngine::first_legal();
        let gateway = EngineGateway::new(
            engine.clone(),
            CountingContext {
                context: strict_human_context(),
                calls: Arc::clone(&calls),
            },
            NoopAnalysisSink,
        );
        let game_id = GameId::from_uuid(uuid::Uuid::from_u128(4));
        let result = gateway
            .request(EnginePurpose::LiveAnalysis { game_id }, test_request())
            .await;

        assert!(matches!(result, Err(GatewayError::Denied(_))));
        assert_eq!(calls.load(Ordering::Relaxed), 1);
        assert_eq!(engine.search_count(), 0);
    }

    #[tokio::test]
    async fn free_and_calibration_skip_context_and_post_game_does_not_set_latch() {
        let calls = Arc::new(AtomicUsize::new(0));
        let writes = Arc::new(AtomicUsize::new(0));
        let mut context = strict_human_context();
        context.state = GameState::Completed;
        let gateway = EngineGateway::new(
            FakeEngine::first_legal(),
            CountingContext {
                context,
                calls: Arc::clone(&calls),
            },
            CountingAnalysisSink(Arc::clone(&writes)),
        );
        let game_id = GameId::from_uuid(uuid::Uuid::from_u128(52));

        gateway
            .request(EnginePurpose::FreeAnalysis, test_request())
            .await
            .expect("free analysis succeeds");
        gateway
            .request(EnginePurpose::Calibration, test_request())
            .await
            .expect("calibration succeeds");
        gateway
            .request(EnginePurpose::PostGameAnalysis { game_id }, test_request())
            .await
            .expect("post-game analysis succeeds");

        assert_eq!(calls.load(Ordering::Relaxed), 1);
        assert_eq!(writes.load(Ordering::Relaxed), 0);
    }

    #[tokio::test]
    async fn each_allowed_training_analysis_routes_a_grant_to_the_sink() {
        let writes = Arc::new(AtomicUsize::new(0));
        let gateway = EngineGateway::new(
            FakeEngine::first_legal(),
            StaticContext(training_human_context()),
            CountingAnalysisSink(Arc::clone(&writes)),
        );
        let game_id = GameId::from_uuid(uuid::Uuid::from_u128(50));

        gateway
            .request(EnginePurpose::LiveAnalysis { game_id }, test_request())
            .await
            .expect("first live analysis");
        gateway
            .request(EnginePurpose::WhatIf { game_id }, test_request())
            .await
            .expect("subsequent what-if analysis");

        assert_eq!(writes.load(Ordering::Relaxed), 2);
    }

    #[tokio::test]
    async fn analysis_latch_failure_fails_closed_before_engine_search() {
        let engine = FakeEngine::first_legal();
        let gateway = EngineGateway::new(
            engine.clone(),
            StaticContext(training_human_context()),
            FailingAnalysisSink,
        );

        let result = gateway
            .request(
                EnginePurpose::LiveAnalysis {
                    game_id: GameId::from_uuid(uuid::Uuid::from_u128(51)),
                },
                test_request(),
            )
            .await;

        assert!(matches!(
            result,
            Err(GatewayError::Session(crate::session::SessionError::Store(
                StoreError::InvariantViolated
            )))
        ));
        assert_eq!(engine.search_count(), 0);
        assert_eq!(
            gateway.audit()[0].decision,
            AuditDecision::Denied("analysis_latch_unavailable")
        );
    }

    #[tokio::test]
    async fn cancel_stops_the_registered_search_for_either_session_mode() {
        for (id, mode) in [(31, CancelMode::PlayBest), (32, CancelMode::Discard)] {
            let engine = FakeEngine::new(FakeBehavior::Hang);
            let gateway = Arc::new(EngineGateway::new(
                engine.clone(),
                StaticContext(strict_human_context()),
                NoopAnalysisSink,
            ));
            let request_gateway = Arc::clone(&gateway);
            let search = tokio::spawn(async move {
                request_gateway
                    .request_with_id(EnginePurpose::FreeAnalysis, test_request(), Some(id))
                    .await
            });
            tokio::time::timeout(Duration::from_secs(1), async {
                while engine.search_count() == 0 {
                    tokio::task::yield_now().await;
                }
            })
            .await
            .expect("search began");

            assert!(gateway.cancel(None, id, mode));
            assert!(
                tokio::time::timeout(Duration::from_secs(1), search)
                    .await
                    .expect("stopped search completed")
                    .expect("search task joined")
                    .is_ok()
            );
            assert!(!gateway.cancel(None, id, mode));
        }
    }

    #[tokio::test]
    async fn active_search_id_is_scoped_by_game_and_cleaned_on_completion() {
        let engine = FakeEngine::new(FakeBehavior::Hang);
        let mut context = strict_human_context();
        context.state = GameState::Completed;
        let gateway = Arc::new(EngineGateway::new(
            engine.clone(),
            StaticContext(context),
            NoopAnalysisSink,
        ));
        let game_a = GameId::from_uuid(uuid::Uuid::from_u128(41));
        let game_b = GameId::from_uuid(uuid::Uuid::from_u128(42));
        let request_gateway = Arc::clone(&gateway);
        let search = tokio::spawn(async move {
            request_gateway
                .request_with_id(
                    EnginePurpose::PostGameAnalysis { game_id: game_a },
                    test_request(),
                    Some(88),
                )
                .await
        });
        tokio::time::timeout(Duration::from_secs(1), async {
            while engine.search_count() == 0 {
                tokio::task::yield_now().await;
            }
        })
        .await
        .expect("search began");

        assert!(!gateway.cancel(Some(game_b), 88, CancelMode::Discard));
        assert!(gateway.cancel(Some(game_a), 88, CancelMode::Discard));
        assert!(
            tokio::time::timeout(Duration::from_secs(1), search)
                .await
                .expect("stopped search completed")
                .expect("search task joined")
                .is_ok()
        );
        assert!(!gateway.cancel(Some(game_a), 88, CancelMode::Discard));
    }

    fn test_request() -> SearchRequest {
        SearchRequest::new(
            SearchPosition::Moves {
                start: None,
                moves: Vec::new(),
            },
            SearchLimits::new(Duration::from_millis(10), None, None)
                .expect("valid test search limits"),
        )
    }

    #[test]
    fn only_background_post_game_work_uses_the_background_lane() {
        let game_id = GameId::from_uuid(uuid::Uuid::from_u128(18));
        assert_eq!(
            priority_for(EnginePurpose::BackgroundAnalysis { game_id }),
            AnalysisPriority::Background
        );
        assert_eq!(
            priority_for(EnginePurpose::PostGameAnalysis { game_id }),
            AnalysisPriority::Interactive
        );
        assert_eq!(
            priority_for(EnginePurpose::LiveAnalysis { game_id }),
            AnalysisPriority::Interactive
        );
    }

    #[tokio::test]
    async fn background_preemption_propagates_without_engine_failure_audit() {
        let engine = FakeEngine::first_legal();
        engine.push(FakeBehavior::Scripted(vec![FakeReply::Error(
            EngineError::Preempted { partial: None },
        )]));
        let mut context = strict_human_context();
        context.state = GameState::Completed;
        let gateway = EngineGateway::new(engine.clone(), StaticContext(context), NoopAnalysisSink);
        let game_id = GameId::from_uuid(uuid::Uuid::from_u128(62));

        let result = gateway
            .request(
                EnginePurpose::BackgroundAnalysis { game_id },
                test_request(),
            )
            .await;

        assert!(matches!(
            result,
            Err(GatewayError::Engine(EngineError::Preempted {
                partial: None
            }))
        ));
        assert_eq!(engine.search_count(), 1);
        let calls = engine.calls();
        assert_eq!(calls.len(), 1);
        let audit = gateway.audit();
        assert_eq!(audit.len(), 1);
        assert_eq!(audit[0].purpose, "background_analysis");
        assert_eq!(audit[0].decision, AuditDecision::Allowed);
    }

    #[test]
    fn computer_move_plan_uses_authoritative_history_seed_profile_cap_and_elo_clamp() {
        let game_id = GameId::from_uuid(uuid::Uuid::from_u128(15));
        let game = Game::new(
            GameSetup {
                game_id,
                matchup: Matchup::HumanComputer,
                mode: Mode::Strict,
                white: Seat {
                    player: PlayerId::from_uuid(uuid::Uuid::from_u128(16)),
                    kind: PlayerKind::Computer,
                },
                black: Seat {
                    player: PlayerId::from_uuid(uuid::Uuid::from_u128(17)),
                    kind: PlayerKind::Human,
                },
                start: StartPosition::Standard,
                clock: None,
            },
            Stamp {
                mono: MonoMs(1),
                wall: WallMs(1),
            },
        )
        .expect("valid game setup")
        .game;
        let stored =
            Personality::new(4, 12, 2500, Some(99), 100, 3).expect("valid stored personality");

        let planned = plan_computer_move(
            game_id,
            &game,
            &stored,
            ActiveProfile {
                max_think: Some(Duration::from_millis(700)),
            },
            Stamp {
                mono: MonoMs(1),
                wall: WallMs(1),
            },
            None,
        )
        .expect("valid search plan");

        assert_eq!(planned.request.limits.movetime, Duration::from_millis(700));
        assert_eq!(planned.request.seed, error_pick_seed(game_id, 0));
        assert!(planned.request.new_game);
        assert!(matches!(
            planned.request.position,
            SearchPosition::Moves { start: None, ref moves } if moves.is_empty()
        ));
        assert_eq!(planned.personality.uci_elo, Some(PINNED_UCI_ELO_RANGE.min));
    }

    #[tokio::test]
    async fn computer_move_dispatches_only_after_policy_and_checks_engine_result() {
        let game_id = GameId::from_uuid(uuid::Uuid::from_u128(21));
        let stamp = Stamp {
            mono: MonoMs(1),
            wall: WallMs(1),
        };
        let initial = Game::new(
            GameSetup {
                game_id,
                matchup: Matchup::HumanComputer,
                mode: Mode::Strict,
                white: Seat {
                    player: PlayerId::from_uuid(uuid::Uuid::from_u128(22)),
                    kind: PlayerKind::Computer,
                },
                black: Seat {
                    player: PlayerId::from_uuid(uuid::Uuid::from_u128(23)),
                    kind: PlayerKind::Human,
                },
                start: StartPosition::Standard,
                clock: None,
            },
            stamp,
        )
        .expect("valid game setup")
        .game;
        let game = initial
            .decide(GameCommand::EngineStarted, stamp)
            .expect("engine turn")
            .game;
        let context = game.context();
        let provider = StaticLiveGame {
            context,
            game: game.clone(),
        };
        let engine = FakeEngine::first_legal();
        let gateway = EngineGateway::new(engine.clone(), provider, NoopAnalysisSink);
        let personality = Personality::new(5, 12, 1000, None, 0, 1).expect("valid personality");

        let choice = gateway
            .computer_move(
                game_id,
                55,
                Side::White,
                &personality,
                ActiveProfile { max_think: None },
                stamp,
            )
            .await
            .expect("legal engine move");

        assert!(
            game.position()
                .is_legal(Move::from_uci(choice.mv.as_str()).expect("valid selected move"))
        );
        assert_eq!(engine.search_count(), 1);
        assert_eq!(gateway.audit()[0].decision, AuditDecision::Allowed);
    }

    #[tokio::test]
    async fn computer_move_engine_acquisition_failure_is_audited_without_search() {
        let game_id = GameId::from_uuid(uuid::Uuid::from_u128(121));
        let stamp = Stamp {
            mono: MonoMs(1),
            wall: WallMs(1),
        };
        let initial = Game::new(
            GameSetup {
                game_id,
                matchup: Matchup::HumanComputer,
                mode: Mode::Strict,
                white: Seat {
                    player: PlayerId::from_uuid(uuid::Uuid::from_u128(122)),
                    kind: PlayerKind::Computer,
                },
                black: Seat {
                    player: PlayerId::from_uuid(uuid::Uuid::from_u128(123)),
                    kind: PlayerKind::Human,
                },
                start: StartPosition::Standard,
                clock: None,
            },
            stamp,
        )
        .expect("valid game setup")
        .game;
        let game = initial
            .decide(GameCommand::EngineStarted, stamp)
            .expect("engine turn")
            .game;
        let factory = AcquisitionFailureFactory::new(FakeEngine::first_legal());
        let factory_probe = factory.clone();
        let calls = Arc::clone(&factory.computer_calls);
        let gateway = EngineGateway::new(
            factory,
            StaticLiveGame {
                context: game.context(),
                game,
            },
            NoopAnalysisSink,
        );
        let personality = Personality::new(5, 12, 1000, None, 0, 1).expect("valid personality");

        let result = gateway
            .computer_move(
                game_id,
                121,
                Side::White,
                &personality,
                ActiveProfile { max_think: None },
                stamp,
            )
            .await;

        assert!(matches!(
            result,
            Err(GatewayError::Engine(EngineError::SpawnFailed))
        ));
        assert_eq!(calls.load(Ordering::Relaxed), 1);
        assert_eq!(factory_probe.engine.search_count(), 0);
        let audit = gateway.audit();
        assert_eq!(audit.len(), 1);
        assert_eq!(audit[0].purpose, "computer_move");
        assert_eq!(audit[0].decision, AuditDecision::EngineFailure);
    }

    #[tokio::test]
    async fn computer_draw_decision_is_policy_gated_and_returns_only_the_decision() {
        let game_id = GameId::from_uuid(uuid::Uuid::from_u128(25));
        let stamp = Stamp {
            mono: MonoMs(1),
            wall: WallMs(1),
        };
        let game = Game::new(
            GameSetup {
                game_id,
                matchup: Matchup::HumanComputer,
                mode: Mode::Strict,
                white: Seat {
                    player: PlayerId::from_uuid(uuid::Uuid::from_u128(26)),
                    kind: PlayerKind::Computer,
                },
                black: Seat {
                    player: PlayerId::from_uuid(uuid::Uuid::from_u128(27)),
                    kind: PlayerKind::Human,
                },
                start: StartPosition::Standard,
                clock: None,
            },
            stamp,
        )
        .expect("valid game setup")
        .game;
        let mut context = game.context();
        context.state = GameState::DrawOffered;
        context.pending_offer = Some(Side::Black);
        let engine = FakeEngine::first_legal();
        let gateway = EngineGateway::new(
            engine.clone(),
            StaticLiveGame { context, game },
            NoopAnalysisSink,
        );
        let personality = Personality::new(5, 12, 1000, None, 0, 1).expect("valid personality");

        let decision = gateway
            .computer_draw_decision(
                game_id,
                56,
                Side::White,
                &personality,
                ActiveProfile { max_think: None },
                stamp,
            )
            .await
            .expect("legal draw evaluation");

        assert_eq!(decision, DrawDecision::Decline);
        assert_eq!(engine.search_count(), 1);
        assert_eq!(gateway.audit()[0].decision, AuditDecision::Allowed);
    }

    #[tokio::test]
    async fn computer_draw_engine_acquisition_failure_is_audited_without_search() {
        let game_id = GameId::from_uuid(uuid::Uuid::from_u128(125));
        let stamp = Stamp {
            mono: MonoMs(1),
            wall: WallMs(1),
        };
        let game = Game::new(
            GameSetup {
                game_id,
                matchup: Matchup::HumanComputer,
                mode: Mode::Strict,
                white: Seat {
                    player: PlayerId::from_uuid(uuid::Uuid::from_u128(126)),
                    kind: PlayerKind::Computer,
                },
                black: Seat {
                    player: PlayerId::from_uuid(uuid::Uuid::from_u128(127)),
                    kind: PlayerKind::Human,
                },
                start: StartPosition::Standard,
                clock: None,
            },
            stamp,
        )
        .expect("valid game setup")
        .game;
        let mut context = game.context();
        context.state = GameState::DrawOffered;
        context.pending_offer = Some(Side::Black);
        let factory = AcquisitionFailureFactory::new(FakeEngine::first_legal());
        let factory_probe = factory.clone();
        let calls = Arc::clone(&factory.computer_calls);
        let gateway =
            EngineGateway::new(factory, StaticLiveGame { context, game }, NoopAnalysisSink);
        let personality = Personality::new(5, 12, 1000, None, 0, 1).expect("valid personality");

        let result = gateway
            .computer_draw_decision(
                game_id,
                125,
                Side::White,
                &personality,
                ActiveProfile { max_think: None },
                stamp,
            )
            .await;

        assert!(matches!(
            result,
            Err(GatewayError::Engine(EngineError::SpawnFailed))
        ));
        assert_eq!(calls.load(Ordering::Relaxed), 1);
        assert_eq!(factory_probe.engine.search_count(), 0);
        let audit = gateway.audit();
        assert_eq!(audit.len(), 1);
        assert_eq!(audit[0].purpose, "computer_draw_decision");
        assert_eq!(audit[0].decision, AuditDecision::EngineFailure);
    }

    #[test]
    fn computer_draw_decision_uses_its_own_side_for_cp_and_mate_scores() {
        for (score, side, expected) in [
            (Score::Cp(0), Side::White, DrawDecision::Accept),
            (Score::Cp(-1), Side::White, DrawDecision::Accept),
            (Score::Cp(1), Side::White, DrawDecision::Decline),
            (Score::Cp(1), Side::Black, DrawDecision::Accept),
            (Score::Cp(-1), Side::Black, DrawDecision::Decline),
            (Score::Mate(-3), Side::White, DrawDecision::Accept),
            (Score::Mate(3), Side::White, DrawDecision::Decline),
            (Score::Mate(3), Side::Black, DrawDecision::Accept),
            (Score::Mate(-3), Side::Black, DrawDecision::Decline),
        ] {
            assert_eq!(draw_decision(score, side), expected);
        }
    }

    #[test]
    fn black_to_move_scores_are_normalized_and_illegal_best_move_is_rejected() {
        let searched = SearchPosition::Moves {
            start: None,
            moves: vec![UciMove::parse("e2e4").expect("valid UCI move")],
        };
        let result = SearchResult {
            best: UciMove::parse("e7e5").expect("valid UCI move"),
            pv: vec![UciMove::parse("e7e5").expect("valid UCI move")],
            score: Score::Cp(40),
            depth: 8,
            lines: vec![PvLine {
                multipv: 1,
                score: Score::Mate(-2),
                depth: 8,
                pv: vec![UciMove::parse("e7e5").expect("valid UCI move")],
            }],
            stopped_early: false,
            elapsed: Duration::from_millis(1),
        };

        let normalized = validate_and_normalize(&searched, result).expect("legal result");
        assert_eq!(normalized.score, Score::Cp(-40));
        assert_eq!(normalized.lines[0].score, Score::Mate(2));

        let illegal = SearchResult {
            best: UciMove::parse("e2e5").expect("syntactically valid UCI move"),
            pv: Vec::new(),
            score: Score::Cp(0),
            depth: 1,
            lines: Vec::new(),
            stopped_early: false,
            elapsed: Duration::ZERO,
        };
        assert!(matches!(
            validate_and_normalize(&searched, illegal),
            Err(EngineError::BadOutput)
        ));
    }
}
