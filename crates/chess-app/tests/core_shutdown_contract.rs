#![cfg(feature = "test-support")]

use std::future::Future;
use std::time::Duration;

use chess_app::test_support::TestCoreBuilder;
use chess_app::{Core, CoreConfig, CoreState, DataDirChoice, DataDirSource, FrontEndKind};

fn shutdown_contract<'a>(core: &'a Core, deadline: Duration) -> impl Future<Output = ()> + 'a {
    core.shutdown(deadline)
}

#[test]
fn core_shutdown_is_callable_from_a_consumer_crate_and_returns_unit() {
    let _public_signature = shutdown_contract;
}

#[tokio::test]
async fn public_core_shutdown_reaches_closed_with_test_support_core() {
    let fixture = TestCoreBuilder::new()
        .with_clock(10, 20)
        .with_rng_seed(42)
        .build(CoreConfig {
            data_dir: DataDirChoice {
                path: std::env::temp_dir().join("ignored-core-shutdown-path"),
                source: DataDirSource::Flag,
            },
            build_version: "test".to_owned(),
            front_end: FrontEndKind::Cli,
        })
        .await
        .expect("fake-engine Core opens without an engine process");

    assert_eq!(fixture.core().state(), CoreState::Ready);
    fixture.core().shutdown(Duration::from_secs(1)).await;
    assert_eq!(fixture.core().state(), CoreState::Closed);
}
