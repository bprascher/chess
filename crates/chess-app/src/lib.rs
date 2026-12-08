//! chess-app facade and application-level orchestration.
#![forbid(unsafe_code)]

mod analysis;
mod convert;
mod core;
mod diag;
mod gateway;
mod journal_codec;
mod protocol;
mod recovery;
mod resume;
mod seams;
mod session;
mod setup;

#[cfg(feature = "test-support")]
pub mod test_support;

pub use chess_domain::GameId;
pub use core::{
    BackupFailureCause, BlockReason, BuildInfo, ConfigError, Core, CoreConfig, CoreState,
    CorrelationId, DataDirChoice, DataDirSource, FrontEndKind, OpenError, StoreProblem,
    StoreUnavailableCause, new_game_uuid, resolve_data_dir,
};
pub use protocol::contract::GameTag;
