//! Recovery-mode command handling that does not require an open Store (DD-APP-01).
//!
//! This module deliberately provides only the restore command. Fresh-store creation and archive
//! import require Store APIs whose change is tracked separately under CR-43.

use std::path::PathBuf;

use chess_store::{
    DataDir, OpenedStore, RestoreReport, RestoreService, Store, StoreError, StoreOptions,
};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecoveryProblem {
    StoreMissing,
    StoreCorrupt,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecoveryState {
    NeedsRecovery(RecoveryProblem),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConfirmedRestore {
    _private: (),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum RecoveryError {
    #[error("restore requires confirmation")]
    ConfirmationRequired,
}

/// Data required to service a recovery command when `Store::open` failed.
#[derive(Debug, Clone)]
pub struct CoreRecovery {
    data_dir: DataDir,
    problem: RecoveryProblem,
}

impl CoreRecovery {
    /// Return a recovery context only for the two failures that DD-APP-01 handles in-core.
    #[must_use]
    pub fn from_store_error(data_dir: DataDir, error: &StoreError) -> Option<Self> {
        let problem = match error {
            StoreError::Missing => RecoveryProblem::StoreMissing,
            StoreError::Corrupt => RecoveryProblem::StoreCorrupt,
            _ => return None,
        };
        Some(Self { data_dir, problem })
    }

    #[must_use]
    pub const fn state(&self) -> RecoveryState {
        RecoveryState::NeedsRecovery(self.problem)
    }

    /// Create the proof token consumed by the destructive restore operation.
    pub fn confirm_restore(confirmed: bool) -> Result<ConfirmedRestore, RecoveryError> {
        if !confirmed {
            return Err(RecoveryError::ConfirmationRequired);
        }
        Ok(ConfirmedRestore { _private: () })
    }

    /// Restore a verified backup without an open Store. On failure this context remains
    /// available to the caller for another recovery command or a fresh open attempt.
    pub async fn restore_backup(
        &self,
        _confirmed: ConfirmedRestore,
        backup: PathBuf,
    ) -> Result<RestoreReport, StoreError> {
        RestoreService::new(self.data_dir.clone())
            .restore(backup)
            .await
    }

    /// Complete the restore transition by reopening the restored store. The caller changes its
    /// Core state only after this returns successfully; on either failure the recovery context
    /// remains available for another command or open attempt.
    pub(crate) async fn restore_and_open_store(
        &self,
        confirmed: ConfirmedRestore,
        backup: PathBuf,
        process_kind: &str,
        build_version: &str,
    ) -> Result<(RestoreReport, OpenedStore), StoreError> {
        let report = self.restore_backup(confirmed, backup).await?;
        let opened = Store::open(
            StoreOptions::new(self.data_dir.clone()).with_process(process_kind, build_version),
        )
        .await?;
        Ok((report, opened))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT_TEST_DIR: AtomicU64 = AtomicU64::new(0);

    #[test]
    fn maps_only_missing_and_corrupt_to_recovery_mode() {
        let data_dir = DataDir::new("test-data");
        let missing = CoreRecovery::from_store_error(data_dir.clone(), &StoreError::Missing)
            .expect("missing store enters recovery mode");
        assert_eq!(
            missing.state(),
            RecoveryState::NeedsRecovery(RecoveryProblem::StoreMissing)
        );

        let corrupt = CoreRecovery::from_store_error(data_dir.clone(), &StoreError::Corrupt)
            .expect("corrupt store enters recovery mode");
        assert_eq!(
            corrupt.state(),
            RecoveryState::NeedsRecovery(RecoveryProblem::StoreCorrupt)
        );

        assert!(CoreRecovery::from_store_error(data_dir, &StoreError::Busy).is_none());
    }

    #[test]
    fn restore_confirmation_is_required_before_a_token_exists() {
        assert_eq!(
            CoreRecovery::confirm_restore(false),
            Err(RecoveryError::ConfirmationRequired)
        );
        assert!(CoreRecovery::confirm_restore(true).is_ok());
    }

    #[tokio::test]
    async fn failed_restore_preserves_backup_and_recovery_context() {
        let test_dir = std::env::temp_dir().join(format!(
            "chess-app-recovery-{}-{}",
            std::process::id(),
            NEXT_TEST_DIR.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&test_dir).expect("create isolated test directory");
        let backup = test_dir.join("backup.db");
        fs::write(&backup, b"unchanged backup bytes").expect("write backup fixture");
        let recovery = CoreRecovery::from_store_error(
            DataDir::new(test_dir.join("data")),
            &StoreError::Missing,
        )
        .expect("missing store has recovery context");
        let confirmed = CoreRecovery::confirm_restore(true).expect("confirmation token");

        let result = recovery.restore_backup(confirmed, backup.clone()).await;

        assert!(matches!(result, Err(StoreError::Corrupt)));
        assert_eq!(
            fs::read(&backup).expect("read preserved backup"),
            b"unchanged backup bytes"
        );
        assert_eq!(
            recovery.state(),
            RecoveryState::NeedsRecovery(RecoveryProblem::StoreMissing)
        );
        fs::remove_dir_all(test_dir).expect("remove isolated test directory");
    }

    #[tokio::test]
    async fn successful_restore_reopens_store_before_recovery_can_transition_to_ready() {
        let scratch = tempfile::tempdir().expect("create scratch directory");
        let source_dir = DataDir::new(scratch.path().join("source"));
        let source = Store::open(StoreOptions::new(source_dir.clone()))
            .await
            .expect("create valid source store");
        drop(source.store);

        let backup = scratch.path().join("backup.db");
        fs::copy(source_dir.db_path(), &backup).expect("copy closed source database");
        let recovery_dir = DataDir::new(scratch.path().join("recovery"));
        fs::create_dir(recovery_dir.root()).expect("create recovery directory");
        fs::copy(source_dir.store_id_path(), recovery_dir.store_id_path())
            .expect("preserve the store identity for restore");
        fs::write(recovery_dir.db_path(), b"corrupt store bytes")
            .expect("write corrupt database to recover");
        let recovery = CoreRecovery::from_store_error(recovery_dir, &StoreError::Corrupt)
            .expect("corrupt store enters recovery mode");

        let (report, reopened) = recovery
            .restore_and_open_store(
                CoreRecovery::confirm_restore(true).expect("confirmed restore"),
                backup,
                "cli",
                "test-build",
            )
            .await
            .expect("restore then reopen the database");

        assert!(report.aside.is_some());
        assert!(!reopened.report.first_launch);
        assert_eq!(
            reopened
                .store
                .get_app_setting("not-present".to_owned())
                .await
                .expect("read reopened store"),
            None
        );
        assert_eq!(
            recovery.state(),
            RecoveryState::NeedsRecovery(RecoveryProblem::StoreCorrupt)
        );
    }
}
