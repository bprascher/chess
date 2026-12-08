use std::path::PathBuf;

use chess_app::{
    BackupFailureCause, BlockReason, BuildInfo, ConfigError, Core, CoreConfig, CoreState,
    CorrelationId, DataDirChoice, DataDirSource, FrontEndKind, OpenError, StoreProblem,
    StoreUnavailableCause, new_game_uuid, resolve_data_dir,
};

fn assert_display<T: std::fmt::Display>() {}

#[test]
fn approved_core_items_are_usable_from_the_crate_root() {
    let _: Option<Core> = None;
    let config = CoreConfig {
        data_dir: DataDirChoice {
            path: PathBuf::from("/tmp/chess"),
            source: DataDirSource::Flag,
        },
        build_version: "2.0.0".to_owned(),
        front_end: FrontEndKind::Desktop,
    };
    assert_eq!(config.front_end, FrontEndKind::Desktop);

    let state = CoreState::NeedsRecovery(StoreProblem::Corrupt);
    assert_eq!(state, CoreState::NeedsRecovery(StoreProblem::Corrupt));
    let _blocked = OpenError::Blocked(BlockReason::BackupFailed {
        cause: BackupFailureCause::CopyFailed,
    });
    let _unavailable = OpenError::StoreUnavailable {
        cause: StoreUnavailableCause::InUse,
    };
    let info = BuildInfo {
        build_version: config.build_version,
        protocol_version: 1,
    };
    assert_eq!(info.protocol_version, 1);
    assert_display::<CorrelationId>();

    assert_eq!(
        resolve_data_dir(None, &|_| None),
        Err(ConfigError::NoDataDir)
    );
    let game = new_game_uuid();
    assert_eq!(game.as_uuid().get_version_num(), 4);
}
