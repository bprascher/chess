//! Private in-process `LegalMoves` route (DD-APP-02 and architecture §5.1).

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use chess_rules::{Fen, Position};

use crate::core::{CommandClass, Host, Lifecycle, Refused};
use crate::recovery::RecoveryProblem;

// The public wire catalog is maintained separately from this private in-process query route.
// Keeping the existing Query/Reply names here avoids changing the lifecycle test seam.
pub(super) mod contract;

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Query {
    LegalMoves { fen: String },
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Reply {
    LegalMoves { moves: Vec<LegalMove> },
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct LegalMove {
    pub(crate) uci: String,
    pub(crate) san: String,
}

/// The in-process dispatcher keeps pending catalogue mappings private. In particular,
/// `ShuttingDown` is distinct from a refusal observed after teardown finishes.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum QueryFailure {
    StoreMissing,
    StoreCorrupt,
    CoreClosed,
    ShuttingDown,
    InvalidFen,
    Internal { id: u64 },
}

impl From<Refused> for QueryFailure {
    fn from(refusal: Refused) -> Self {
        match refusal {
            Refused::NeedsRecovery(RecoveryProblem::StoreMissing) => Self::StoreMissing,
            Refused::NeedsRecovery(RecoveryProblem::StoreCorrupt) => Self::StoreCorrupt,
            Refused::Closed => Self::CoreClosed,
            Refused::Closing => Self::ShuttingDown,
            Refused::NotInRecovery => internal_failure("ordinary_query_admission"),
        }
    }
}

pub(crate) struct FrontEndSession<H: Host> {
    core: Arc<Lifecycle<H>>,
}

impl<H: Host> FrontEndSession<H> {
    pub(crate) fn new(core: Arc<Lifecycle<H>>) -> Self {
        Self { core }
    }

    pub(crate) async fn query(&self, query: Query) -> Result<Reply, QueryFailure> {
        let core = Arc::clone(&self.core);
        tokio::spawn(async move {
            let _admitted = core.admit(CommandClass::Ordinary).await?;
            match query {
                Query::LegalMoves { fen } => legal_moves(&fen),
            }
        })
        .await
        .map_err(|error| {
            internal_failure(if error.is_panic() {
                "query_task_panicked"
            } else {
                "query_task_cancelled"
            })
        })?
    }
}

fn legal_moves(fen: &str) -> Result<Reply, QueryFailure> {
    let position = Position::from_fen(&Fen::parse(fen).map_err(|_| QueryFailure::InvalidFen)?);
    let moves = position
        .legal_moves()
        .into_iter()
        .map(|mv| {
            let san = position
                .san(mv)
                .map_err(|_| internal_failure("generated_move_has_no_san"))?;
            Ok::<_, QueryFailure>(LegalMove {
                uci: mv.to_uci(),
                san: san.to_string(),
            })
        })
        .collect::<Result<_, _>>()?;
    Ok(Reply::LegalMoves { moves })
}

fn internal_failure(reason: &'static str) -> QueryFailure {
    // A correlation key for this process's diagnostic messages. No input or panic text is logged.
    static NEXT_ID: AtomicU64 = AtomicU64::new(1);
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    tracing::error!(id, reason, "query failed internally");
    QueryFailure::Internal { id }
}
