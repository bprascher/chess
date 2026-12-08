use super::*;

use chess_store::{BackupCause, ExclusiveReason, UnavailableCause};

#[test]
fn each_front_end_kind_maps_to_the_store_process_kind() {
    assert_eq!(FrontEndKind::Cli.store_kind(), "cli");
    assert_eq!(FrontEndKind::Server.store_kind(), "server");
    assert_eq!(FrontEndKind::Desktop.store_kind(), "desktop");
}

#[test]
fn data_directory_resolution_uses_flag_environment_then_home() {
    let env = |key: &str| match key {
        "CHESS_DATA_DIR" => Some("/env/chess".to_owned()),
        "HOME" => Some("/home/player".to_owned()),
        _ => None,
    };
    let flag = resolve_data_dir(Some(Path::new("/flag/chess")), &env).unwrap();
    assert_eq!(flag.path, PathBuf::from("/flag/chess"));
    assert_eq!(flag.source, DataDirSource::Flag);

    let from_env = resolve_data_dir(None, &env).unwrap();
    assert_eq!(from_env.path, PathBuf::from("/env/chess"));
    assert_eq!(from_env.source, DataDirSource::Env);

    let default = resolve_data_dir(None, &|key| match key {
        "HOME" => Some("/home/player".to_owned()),
        _ => None,
    })
    .unwrap();
    assert_eq!(
        default.path,
        PathBuf::from("/home/player/Library/Application Support/Chess")
    );
    assert_eq!(default.source, DataDirSource::Default);

    assert_eq!(
        resolve_data_dir(None, &|_| None),
        Err(ConfigError::NoDataDir)
    );
}

#[test]
fn recovery_problem_and_phase_map_to_public_core_state() {
    assert_eq!(
        StoreProblem::from(RecoveryProblem::StoreMissing),
        StoreProblem::Missing
    );
    assert_eq!(
        StoreProblem::from(RecoveryProblem::StoreCorrupt),
        StoreProblem::Corrupt
    );
    assert_eq!(state_from_phase(Phase::Ready), CoreState::Ready);
    assert_eq!(
        state_from_phase(Phase::NeedsRecovery(RecoveryProblem::StoreMissing)),
        CoreState::NeedsRecovery(StoreProblem::Missing)
    );
    assert_eq!(
        state_from_phase(Phase::NeedsRecovery(RecoveryProblem::StoreCorrupt)),
        CoreState::NeedsRecovery(StoreProblem::Corrupt)
    );
    assert_eq!(state_from_phase(Phase::ShuttingDown), CoreState::Closed);
    assert_eq!(state_from_phase(Phase::Closed), CoreState::Closed);
}

#[test]
fn store_open_failure_mappings_match_the_public_taxonomy() {
    let id = CorrelationId::new(42);
    assert_eq!(
        map_store_open_error(StoreError::Missing, id),
        None,
        "missing creates recovery mode"
    );
    assert_eq!(map_store_open_error(StoreError::Corrupt, id), None);
    assert_eq!(
        map_store_open_error(StoreError::SchemaTooNew { db: 8, app: 7 }, id),
        Some(OpenError::Blocked(BlockReason::SchemaTooNew {
            db_version: 8,
            app_version: 7,
        }))
    );
    for (lower, public) in [
        (BackupCause::TargetExists, BackupFailureCause::TargetExists),
        (
            BackupCause::Io(std::io::ErrorKind::PermissionDenied),
            BackupFailureCause::Io(std::io::ErrorKind::PermissionDenied),
        ),
        (BackupCause::CopyFailed, BackupFailureCause::CopyFailed),
        (BackupCause::VerifyFailed, BackupFailureCause::VerifyFailed),
    ] {
        assert_eq!(
            map_store_open_error(StoreError::BackupFailed { cause: lower }, id),
            Some(OpenError::Blocked(BlockReason::BackupFailed {
                cause: public
            }))
        );
    }
    assert_eq!(
        map_store_open_error(
            StoreError::OtherVersionRunning {
                version: "1.2.3".to_owned(),
                kind: "server".to_owned(),
            },
            id,
        ),
        Some(OpenError::Blocked(BlockReason::OtherVersionRunning {
            version: "1.2.3".to_owned(),
            kind: "server".to_owned(),
        }))
    );

    for (lower, public) in [
        (UnavailableCause::DiskFull, StoreUnavailableCause::DiskFull),
        (UnavailableCause::ReadOnly, StoreUnavailableCause::ReadOnly),
        (
            UnavailableCause::Permission,
            StoreUnavailableCause::Permission,
        ),
        (
            UnavailableCause::Io(std::io::ErrorKind::BrokenPipe),
            StoreUnavailableCause::Io(std::io::ErrorKind::BrokenPipe),
        ),
    ] {
        assert_eq!(
            map_store_open_error(StoreError::Unavailable { cause: lower }, id),
            Some(OpenError::StoreUnavailable { cause: public })
        );
    }
    assert_eq!(
        map_store_open_error(StoreError::Busy, id),
        Some(OpenError::StoreUnavailable {
            cause: StoreUnavailableCause::Busy
        })
    );
    assert_eq!(
        map_store_open_error(
            StoreError::Exclusive {
                reason: ExclusiveReason::Migration,
            },
            id,
        ),
        Some(OpenError::StoreUnavailable {
            cause: StoreUnavailableCause::InUse
        })
    );
    assert_eq!(
        map_store_open_error(
            StoreError::DurabilityUnsupported {
                path: PathBuf::from("/private/sensitive"),
                errno: 95,
            },
            id,
        ),
        Some(OpenError::StoreUnavailable {
            cause: StoreUnavailableCause::DurabilityUnsupported { errno: 95 }
        })
    );
    let redacted = map_store_open_error(
        StoreError::DurabilityUnsupported {
            path: PathBuf::from("/private/sensitive"),
            errno: 95,
        },
        id,
    )
    .unwrap();
    assert!(!format!("{redacted:?}").contains("/private/sensitive"));
    assert_eq!(
        map_store_open_error(StoreError::Internal, id),
        Some(OpenError::Internal { id })
    );
}

#[test]
fn lifecycle_errors_fallback_to_internal_without_exposing_lower_error_details() {
    let id = CorrelationId::new(1001);
    let error = map_lifecycle_error(LifecycleError::Task, id);
    assert_eq!(error, OpenError::Internal { id });
    assert_eq!(
        error.to_string(),
        "internal startup failure (diagnostic id 1001)"
    );
    assert!(!format!("{error:?}").contains("1001"));
}

#[test]
fn opaque_correlation_id_has_stable_decimal_display() {
    let id = CorrelationId::new(12345);
    assert_eq!(id.to_string(), "12345");
    assert_eq!(format!("{id:?}"), "CorrelationId(<opaque>)");
}

#[test]
fn uuid_helper_returns_v4_game_ids() {
    let id = new_game_uuid();
    assert_eq!(id.as_uuid().get_version_num(), 4);
    assert_eq!(id.as_uuid().get_variant(), uuid::Variant::RFC4122);
}

#[test]
fn core_exports_are_named_and_no_internal_module_is_public() {
    let source = include_str!("../lib.rs");
    assert!(!source.contains("pub mod "));
    assert!(!source.contains("pub use *"));
    assert!(source.contains("pub use core::{"));
}
