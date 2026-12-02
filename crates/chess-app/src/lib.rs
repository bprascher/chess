//! chess-app facade and application-level orchestration.
#![forbid(unsafe_code)]

mod convert;
pub mod gateway;
pub mod journal_codec;
pub mod recovery;
pub mod resume;
pub mod session;
pub mod setup;
