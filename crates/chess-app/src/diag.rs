//! DD-APP-16: typed, identifier-only application diagnostics.
//!
//! Producers can enqueue only the event variants below. File I/O is performed by a
//! dedicated thread; a full queue or a failed write never blocks the caller.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, SyncSender, TrySendError};
use std::thread::{self, JoinHandle};
use std::time::{SystemTime, UNIX_EPOCH};

use chess_store::StoreError;

use crate::core::CorrelationId;

const MAX_LOG_BYTES: u64 = 10 * 1024 * 1024;
const ROTATIONS: usize = 3;
const QUEUE_CAPACITY: usize = 256;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ProcessKind {
    Cli,
    Server,
    Desktop,
    Other,
}

impl ProcessKind {
    pub(crate) fn from_store_value(value: &str) -> Self {
        match value {
            "cli" => Self::Cli,
            "server" => Self::Server,
            "desktop" => Self::Desktop,
            _ => Self::Other,
        }
    }

    fn code(self) -> &'static str {
        match self {
            Self::Cli => "cli",
            Self::Server => "server",
            Self::Desktop => "desktop",
            Self::Other => "other",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Level {
    Info,
    Warn,
    Error,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DiagEvent {
    StartupStarted {
        process: ProcessKind,
    },
    StartupReady {
        process: ProcessKind,
    },
    StartupRecovery {
        process: ProcessKind,
        store_problem: &'static str,
    },
    RecoverySucceeded {
        operation: &'static str,
        set_aside_entries: u64,
        games_created: u64,
        games_replayed: u64,
        games_finalised: u64,
        games_skipped: u64,
        moves_recovered: u64,
        unrestored_journals: u64,
    },
    StartupFailed {
        id: CorrelationId,
        code: &'static str,
    },
    DroppedLines {
        count: u64,
    },
}

enum Message {
    Event(Level, DiagEvent),
    Stop,
}

struct Inner {
    sender: Option<SyncSender<Message>>,
    task: Option<JoinHandle<()>>,
    next_id: AtomicU64,
    queue_drops: AtomicU64,
}

/// A cloneable producer handle. Dropping the final handle drains the queue and joins the writer.
#[derive(Clone)]
pub(crate) struct DiagnosticLog(Arc<Inner>);

impl DiagnosticLog {
    pub(crate) fn open(data_dir: &Path, process_kind: &str) -> DiagnosticLog {
        let kind = ProcessKind::from_store_value(process_kind);
        let path = data_dir
            .join("logs")
            .join(format!("chess-{}.log", kind.code()));
        let (sender, receiver) = mpsc::sync_channel(QUEUE_CAPACITY);
        let task = thread::Builder::new()
            .name("chess-diagnostic-log".to_owned())
            .spawn(move || writer_loop(path, receiver))
            .ok();
        DiagnosticLog(Arc::new(Inner {
            sender: task.as_ref().map(|_| sender),
            task,
            next_id: AtomicU64::new(1),
            queue_drops: AtomicU64::new(0),
        }))
    }

    pub(crate) fn correlation_id(&self) -> CorrelationId {
        CorrelationId::new(self.0.next_id.fetch_add(1, Ordering::Relaxed))
    }

    pub(crate) fn event(&self, level: Level, event: DiagEvent) {
        let Some(sender) = self.0.sender.as_ref() else {
            return;
        };
        let dropped = self.0.queue_drops.swap(0, Ordering::Relaxed);
        if dropped > 0 {
            match sender.try_send(Message::Event(
                Level::Warn,
                DiagEvent::DroppedLines { count: dropped },
            )) {
                Ok(()) => {}
                Err(TrySendError::Full(_)) => {
                    self.0.queue_drops.fetch_add(dropped, Ordering::Relaxed);
                    self.0.queue_drops.fetch_add(1, Ordering::Relaxed);
                    return;
                }
                Err(TrySendError::Disconnected(_)) => return,
            }
        }
        if let Err(error) = sender.try_send(Message::Event(level, event)) {
            match error {
                TrySendError::Full(_) => {
                    self.0.queue_drops.fetch_add(1, Ordering::Relaxed);
                }
                TrySendError::Disconnected(_) => {}
            }
        }
    }
}

impl Drop for Inner {
    fn drop(&mut self) {
        if let Some(sender) = self.sender.take() {
            let _ = sender.send(Message::Stop);
        }
        if let Some(task) = self.task.take() {
            let _ = task.join();
        }
    }
}

fn writer_loop(path: PathBuf, receiver: mpsc::Receiver<Message>) {
    let mut writer = RotatingFile::new(path);
    let mut failed_writes = 0_u64;
    while let Ok(message) = receiver.recv() {
        match message {
            Message::Stop => break,
            Message::Event(level, event) => {
                if failed_writes > 0 {
                    let dropped = format_line(
                        Level::Warn,
                        DiagEvent::DroppedLines {
                            count: failed_writes,
                        },
                    );
                    if writer.write_line(&dropped).is_ok() {
                        failed_writes = 0;
                    } else {
                        failed_writes = failed_writes.saturating_add(1);
                        continue;
                    }
                }
                let line = format_line(level, event);
                emit_trace(level, &line);
                if writer.write_line(&line).is_err() {
                    failed_writes = failed_writes.saturating_add(1);
                }
            }
        }
    }
}

fn emit_trace(level: Level, line: &str) {
    match level {
        Level::Info => tracing::event!(
            target: "chess_app::diag",
            tracing::Level::INFO,
            message = %line
        ),
        Level::Warn => tracing::event!(
            target: "chess_app::diag",
            tracing::Level::WARN,
            message = %line
        ),
        Level::Error => tracing::event!(
            target: "chess_app::diag",
            tracing::Level::ERROR,
            message = %line
        ),
    }
}

struct RotatingFile {
    path: PathBuf,
    file: Option<File>,
    length: u64,
}

impl RotatingFile {
    fn new(path: PathBuf) -> Self {
        Self {
            path,
            file: None,
            length: 0,
        }
    }

    fn write_line(&mut self, line: &str) -> io::Result<()> {
        self.ensure_open()?;
        let length = line.len() as u64 + 1;
        if self.length.saturating_add(length) > MAX_LOG_BYTES {
            self.rotate()?;
        }
        let Some(file) = self.file.as_mut() else {
            return Err(io::Error::new(
                io::ErrorKind::Other,
                "diagnostic file was not opened",
            ));
        };
        file.write_all(line.as_bytes())?;
        file.write_all(b"\n")?;
        file.flush()?;
        self.length = self.length.saturating_add(length);
        Ok(())
    }

    fn ensure_open(&mut self) -> io::Result<()> {
        if self.file.is_some() {
            return Ok(());
        }
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)?;
        }
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)?;
        self.length = file.metadata()?.len();
        self.file = Some(file);
        Ok(())
    }

    fn rotate(&mut self) -> io::Result<()> {
        self.file.take();
        for index in (1..ROTATIONS - 1).rev() {
            let source = rotation_path(&self.path, index);
            let target = rotation_path(&self.path, index + 1);
            match fs::remove_file(&target) {
                Ok(()) => {}
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => return Err(error),
            }
            match fs::rename(source, target) {
                Ok(()) => {}
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => return Err(error),
            }
        }
        let first = rotation_path(&self.path, 1);
        match fs::remove_file(&first) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
        match fs::rename(&self.path, &first) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
        self.length = 0;
        self.ensure_open()
    }
}

pub(crate) fn store_open_code(error: &StoreError) -> &'static str {
    match error {
        StoreError::Busy => "store_busy",
        StoreError::Unavailable { .. } => "store_unavailable",
        StoreError::Corrupt => "store_corrupt",
        StoreError::Missing => "store_missing",
        StoreError::SchemaTooNew { .. } => "schema_too_new",
        StoreError::BackupFailed { .. } => "backup_failed",
        StoreError::OtherVersionRunning { .. } => "other_version_running",
        StoreError::Exclusive { .. } => "store_in_use",
        StoreError::DurabilityUnsupported { .. } => "durability_unsupported",
        _ => "store_open_failed",
    }
}

fn rotation_path(path: &Path, index: usize) -> PathBuf {
    PathBuf::from(format!("{}.{}", path.display(), index))
}

fn format_line(level: Level, event: DiagEvent) -> String {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_millis());
    let level = match level {
        Level::Info => "INFO",
        Level::Warn => "WARN",
        Level::Error => "ERROR",
    };
    let event = match event {
        DiagEvent::StartupStarted { process } => {
            format!("event=startup_started process={}", process.code())
        }
        DiagEvent::StartupReady { process } => {
            format!("event=startup_ready process={}", process.code())
        }
        DiagEvent::StartupRecovery {
            process,
            store_problem,
        } => format!(
            "event=startup_recovery process={} store_problem={}",
            process.code(),
            scrub_detail(store_problem)
        ),
        DiagEvent::RecoverySucceeded {
            operation,
            set_aside_entries,
            games_created,
            games_replayed,
            games_finalised,
            games_skipped,
            moves_recovered,
            unrestored_journals,
        } => format!(
            "event=recovery_succeeded operation={} set_aside_entries={} games_created={} games_replayed={} games_finalised={} games_skipped={} moves_recovered={} unrestored_journals={}",
            scrub_detail(operation),
            set_aside_entries,
            games_created,
            games_replayed,
            games_finalised,
            games_skipped,
            moves_recovered,
            unrestored_journals,
        ),
        DiagEvent::StartupFailed { id, code } => {
            format!("event=startup_failed id={} code={}", id, scrub_detail(code))
        }
        DiagEvent::DroppedLines { count } => {
            format!("event=dropped_lines count={count}")
        }
    };
    format!("ts_ms={timestamp} level={level} {event}")
}

/// Keep the category before the first colon; store/engine displays may append data after it.
fn scrub_detail(detail: &str) -> &str {
    detail
        .split_once(':')
        .map_or(detail, |(category, _)| category)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn startup_events_contain_only_typed_safe_fields() {
        let line = format_line(
            Level::Error,
            DiagEvent::StartupFailed {
                id: CorrelationId::new(41),
                code: "store_unavailable: secret-path",
            },
        );
        assert!(line.contains("id=41"));
        assert!(line.contains("code=store_unavailable"));
        assert!(!line.contains("secret-path"));
        assert!(!line.contains("/Users/"));
    }

    #[test]
    fn process_kind_maps_to_separate_log_paths() {
        for (raw, expected) in [("cli", "cli"), ("server", "server"), ("desktop", "desktop")] {
            let path = Path::new("/root/logs").join(format!(
                "chess-{}.log",
                ProcessKind::from_store_value(raw).code()
            ));
            assert_eq!(
                path.file_name().unwrap().to_string_lossy(),
                format!("chess-{expected}.log")
            );
        }
    }

    #[test]
    fn rotating_file_keeps_three_generations() {
        let dir = tempfile::TempDir::new().unwrap();
        let path = dir.path().join("chess-cli.log");
        let mut output = RotatingFile::new(path.clone());
        for index in 0..5 {
            output.length = MAX_LOG_BYTES;
            output
                .write_line(&format!("line-{index}"))
                .expect("rotation and write");
        }
        assert!(path.exists());
        assert!(rotation_path(&path, 1).exists());
        assert!(rotation_path(&path, 2).exists());
        assert!(!rotation_path(&path, 3).exists());
        let active = fs::read_to_string(path).unwrap();
        assert!(active.contains("line-4"));
    }

    #[test]
    fn diagnostic_writer_writes_under_process_kind_without_sensitive_fields() {
        let dir = tempfile::TempDir::new().unwrap();
        let path = dir.path().join("logs/chess-server.log");
        let log = DiagnosticLog::open(dir.path(), "server");
        log.event(
            Level::Info,
            DiagEvent::StartupReady {
                process: ProcessKind::Server,
            },
        );
        drop(log);
        let content = fs::read_to_string(path).unwrap();
        assert!(content.contains("event=startup_ready process=server"));
        assert!(!content.contains("path="));
        assert!(!content.contains("name="));
    }

    #[test]
    fn recovery_success_logs_summary_counts_without_report_paths() {
        let line = format_line(
            Level::Info,
            DiagEvent::RecoverySucceeded {
                operation: "create_fresh_store",
                set_aside_entries: 3,
                games_created: 0,
                games_replayed: 0,
                games_finalised: 0,
                games_skipped: 0,
                moves_recovered: 0,
                unrestored_journals: 0,
            },
        );
        assert!(line.contains("event=recovery_succeeded operation=create_fresh_store"));
        assert!(line.contains("set_aside_entries=3"));
        assert!(!line.contains("/Users/"));
    }
}
