use std::path::PathBuf;
use std::time::Duration;

use chess_app::test_support::{FaultPlan, TestCoreBuilder};
use chess_app::{CoreConfig, CoreState, DataDirChoice, DataDirSource, FrontEndKind, OpenError};

fn config(path: PathBuf) -> CoreConfig {
    CoreConfig {
        data_dir: DataDirChoice {
            path,
            source: DataDirSource::Flag,
        },
        build_version: "test".to_owned(),
        front_end: FrontEndKind::Cli,
    }
}

#[tokio::test]
async fn builder_uses_opaque_test_controls_and_core_public_api() {
    let caller_path = std::env::temp_dir().join("not-used-by-default-builder");
    let fixture = TestCoreBuilder::new()
        .with_clock(10, 20)
        .with_rng_seed(42)
        .with_fault_plan(FaultPlan::new())
        .build(config(caller_path))
        .await
        .expect("test Core opens without an engine process");

    assert_eq!(fixture.core().state(), CoreState::Ready);
    fixture.advance_clock(5, 7);
    fixture.core().shutdown(Duration::from_secs(1)).await;
    assert_eq!(fixture.core().state(), CoreState::Closed);
}

#[tokio::test]
async fn builder_accepts_a_caller_data_directory() {
    let directory = tempfile::tempdir().expect("temporary parent");
    let data_dir = directory.path().join("custom-data");
    let fixture = TestCoreBuilder::new()
        .with_data_dir(data_dir.clone())
        .build(config(directory.path().join("ignored")))
        .await
        .expect("test Core opens in the selected directory");

    assert_eq!(fixture.core().state(), CoreState::Ready);
    assert!(data_dir.exists());
    fixture.core().shutdown(Duration::from_secs(1)).await;
}

#[tokio::test]
async fn fault_plan_install_failure_has_a_logged_nonzero_diagnostic_id() {
    let directory = tempfile::tempdir().expect("temporary parent");
    let data_dir = directory.path().join("invalid-plan");
    let result = TestCoreBuilder::new()
        .with_data_dir(data_dir.clone())
        .with_fault_plan(FaultPlan::new().errno("not_a_store_failpoint", 5))
        .build(config(data_dir.clone()))
        .await;
    let error = match result {
        Ok(_) => panic!("unknown fault plan should be rejected"),
        Err(error) => error,
    };
    let OpenError::Internal { id } = error else {
        panic!("fault installation failures use the existing internal error category")
    };
    assert_ne!(id.to_string(), "0");

    let log = std::fs::read_to_string(data_dir.join("logs/chess-cli.log"))
        .expect("the failure diagnostic was written");
    assert!(log.contains("code=test_fault_install_failed"));
    assert!(!log.contains("not_a_store_failpoint"));
    assert!(!log.contains(&data_dir.display().to_string()));
}

#[test]
fn test_support_is_feature_gated_and_not_a_root_reexport() {
    let source = include_str!("../src/lib.rs");
    assert!(source.contains("#[cfg(feature = \"test-support\")]\npub mod test_support;"));
    assert!(!source.contains("pub use test_support"));
}
