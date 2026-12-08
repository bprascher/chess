//! Internal test-support seams shared by the Core and engine gateway.

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

use chess_engine::{Engine, EngineError, EngineHandle, Health, SearchRequest, SearchResult};

#[cfg(feature = "test-support")]
use chess_engine::FakeEngine;
#[cfg(feature = "test-support")]
use std::sync::Arc;

/// An app-owned, awaitable engine shutdown action.
pub(crate) struct EngineShutdownHandle(Pin<Box<dyn Future<Output = ()> + Send + 'static>>);

impl EngineShutdownHandle {
    pub(crate) fn new(future: impl Future<Output = ()> + Send + 'static) -> Self {
        Self(Box::pin(future))
    }
}

impl Future for EngineShutdownHandle {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        self.get_mut().0.as_mut().poll(cx)
    }
}

/// The two engine implementations admitted by D-121. The Fake variant exists only in tests
/// and in the explicitly enabled test-support profile.
#[derive(Clone)]
pub(crate) enum AppEngine {
    Real(EngineHandle),
    #[cfg(feature = "test-support")]
    Fake(Arc<FakeEngine>),
}

impl AppEngine {
    /// Reads the real engine handshake or the documented fixed fake name.
    pub(crate) async fn version(&self) -> Result<String, EngineError> {
        match self {
            Self::Real(handle) => {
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
                report
                    .info
                    .id_name
                    .filter(|name| !name.is_empty())
                    .ok_or(EngineError::BadOutput)
            }
            #[cfg(feature = "test-support")]
            Self::Fake(_) => Ok("FakeEngine".to_owned()),
        }
    }
}

impl Engine for AppEngine {
    async fn search(&self, request: SearchRequest) -> Result<SearchResult, EngineError> {
        match self {
            Self::Real(engine) => engine.search(request).await,
            #[cfg(feature = "test-support")]
            Self::Fake(engine) => engine.search(request).await,
        }
    }

    fn stop(&self) {
        match self {
            Self::Real(engine) => engine.stop(),
            #[cfg(feature = "test-support")]
            Self::Fake(engine) => engine.stop(),
        }
    }

    fn health(&self) -> Health {
        match self {
            Self::Real(engine) => engine.health(),
            #[cfg(feature = "test-support")]
            Self::Fake(engine) => engine.health(),
        }
    }
}
