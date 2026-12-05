//! chess-app facade and application-level orchestration.
#![forbid(unsafe_code)]

mod analysis;
mod convert;
mod core;
pub mod gateway;
pub mod journal_codec;
mod protocol;
pub mod recovery;
pub mod resume;
pub mod session;
pub mod setup;
