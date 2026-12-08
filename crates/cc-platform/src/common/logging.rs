//! Structured rotating file logging with secret redaction support (`RNF-19`).

use std::fs;
use std::path::PathBuf;

use thiserror::Error;
use tracing::Subscriber;
use tracing_appender::non_blocking::WorkerGuard;
use tracing_appender::rolling::{RollingFileAppender, Rotation};
use tracing_subscriber::EnvFilter;
use tracing_subscriber::fmt::MakeWriter;

/// Errors that can occur while initializing structured logging.
#[derive(Debug, Error)]
pub enum LoggingError {
    /// Failed to create the target log directory on disk.
    #[error("failed to create log directory `{path}`: {source}")]
    CreateLogDir {
        /// Directory path that could not be created.
        path: PathBuf,
        /// Underlying I/O error.
        source: std::io::Error,
    },

    /// Failed to configure the rolling file appender.
    #[error("failed to initialize rolling log appender: {0}")]
    RollingAppender(String),

    /// Failed to parse the configured `EnvFilter` directive.
    #[error("invalid log filter directive `{directive}`: {reason}")]
    InvalidFilter {
        /// The filter directive that failed to parse.
        directive: String,
        /// Detailed parse error message.
        reason: String,
    },

    /// Failed to install the global tracing subscriber.
    #[error("failed to set global tracing subscriber: {0}")]
    InitSubscriber(String),
}

/// Configuration for the structured rotating file logger.
#[derive(Debug, Clone)]
pub struct LogConfig {
    /// Directory where rotated log files are stored.
    pub log_dir: PathBuf,
    /// Filename prefix for rotated log files (e.g., `"c-connect"`).
    pub file_prefix: String,
    /// Maximum number of rotated log files retained on disk.
    pub max_log_files: usize,
    /// `tracing_subscriber::EnvFilter` directive (e.g., `"info"` or `"cc_desktop=debug,info"`).
    pub env_filter: String,
}

impl LogConfig {
    /// Creates a [`LogConfig`] with sensible defaults (7 daily log files, `info` level).
    #[must_use]
    pub fn new(log_dir: PathBuf, file_prefix: impl Into<String>) -> Self {
        Self {
            log_dir,
            file_prefix: file_prefix.into(),
            max_log_files: 7,
            env_filter: String::from("info"),
        }
    }
}

/// RAII guard that keeps the non-blocking log writer alive and flushes buffered logs on drop.
pub struct LogGuard {
    _worker_guard: WorkerGuard,
}

/// Builds a daily-rotating [`RollingFileAppender`] for the provided [`LogConfig`].
///
/// Creates `config.log_dir` if it does not already exist.
pub fn build_rotating_appender(config: &LogConfig) -> Result<RollingFileAppender, LoggingError> {
    fs::create_dir_all(&config.log_dir).map_err(|source| LoggingError::CreateLogDir {
        path: config.log_dir.clone(),
        source,
    })?;

    RollingFileAppender::builder()
        .rotation(Rotation::DAILY)
        .filename_prefix(&config.file_prefix)
        .max_log_files(config.max_log_files)
        .build(&config.log_dir)
        .map_err(|err| LoggingError::RollingAppender(err.to_string()))
}

/// Builds a structured tracing [`Subscriber`] writing plain-text (non-ANSI) logs to `writer`.
pub fn build_subscriber<W>(writer: W, env_filter: &str) -> Result<impl Subscriber + Send + Sync, LoggingError>
where
    W: for<'a> MakeWriter<'a> + Send + Sync + 'static,
{
    let filter = EnvFilter::try_new(env_filter).map_err(|err| LoggingError::InvalidFilter {
        directive: env_filter.to_owned(),
        reason: err.to_string(),
    })?;

    Ok(tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(writer)
        .with_ansi(false)
        .with_target(true)
        .finish())
}

/// Initializes the global structured rotating file logger.
///
/// Keep the returned [`LogGuard`] alive for the lifetime of the process so buffered log
/// entries are flushed before exit.
pub fn init_rotating_file_logger(config: &LogConfig) -> Result<LogGuard, LoggingError> {
    let appender = build_rotating_appender(config)?;
    let (non_blocking, worker_guard) = tracing_appender::non_blocking(appender);
    let subscriber = build_subscriber(non_blocking, &config.env_filter)?;

    tracing::subscriber::set_global_default(subscriber).map_err(|err| LoggingError::InitSubscriber(err.to_string()))?;

    Ok(LogGuard {
        _worker_guard: worker_guard,
    })
}

#[cfg(test)]
mod tests {
    use std::io;
    use std::sync::{Arc, Mutex};

    use cc_domain::redacted::{REDACTED_PLACEHOLDER, Redacted};
    use tempfile::tempdir;

    use super::*;

    #[derive(Clone, Default)]
    struct SharedBuffer {
        bytes: Arc<Mutex<Vec<u8>>>,
    }

    impl SharedBuffer {
        fn contents(&self) -> String {
            let guard = self.bytes.lock().expect("buffer mutex poisoned");
            String::from_utf8(guard.clone()).expect("log output must be valid UTF-8")
        }
    }

    struct SharedBufferWriter {
        bytes: Arc<Mutex<Vec<u8>>>,
    }

    impl io::Write for SharedBufferWriter {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            let mut guard = self.bytes.lock().expect("buffer mutex poisoned");
            guard.extend_from_slice(buf);
            Ok(buf.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    impl<'a> MakeWriter<'a> for SharedBuffer {
        type Writer = SharedBufferWriter;

        fn make_writer(&'a self) -> Self::Writer {
            SharedBufferWriter {
                bytes: Arc::clone(&self.bytes),
            }
        }
    }

    #[test]
    fn structured_logger_redacts_passwords_admin_credentials_and_clipboard_content() {
        let buffer = SharedBuffer::default();
        let subscriber = build_subscriber(buffer.clone(), "debug").expect("subscriber should build");

        let unattended_password = Redacted::new("Unattended#Secret99");
        let admin_password = Redacted::new("CorpAdmin!Pass2026");
        let clipboard_payload = Redacted::new("CONFIDENTIAL-CLIPBOARD-TOKEN-XYZ");

        tracing::subscriber::with_default(subscriber, || {
            tracing::info!(
                flow = "unattended_auth",
                password = %unattended_password,
                "verifying unattended session credentials"
            );
            tracing::info!(
                flow = "elevation_handover",
                admin_user = "corp\\tech-admin",
                admin_password = ?admin_password,
                "attempting administrative elevation"
            );
            tracing::debug!(
                flow = "clipboard_sync",
                payload = %clipboard_payload,
                "processing clipboard update"
            );
        });

        let output = buffer.contents();
        assert!(output.contains("verifying unattended session credentials"));
        assert!(output.contains("attempting administrative elevation"));
        assert!(output.contains("processing clipboard update"));
        assert!(output.contains(REDACTED_PLACEHOLDER));

        assert!(!output.contains("Unattended#Secret99"));
        assert!(!output.contains("CorpAdmin!Pass2026"));
        assert!(!output.contains("CONFIDENTIAL-CLIPBOARD-TOKEN-XYZ"));
    }

    #[test]
    fn rotating_file_logger_writes_structured_events_to_disk() {
        let temp = tempdir().expect("tempdir should be created");
        let config = LogConfig::new(temp.path().join("logs"), "c-connect-test");
        let appender = build_rotating_appender(&config).expect("rolling appender should build");
        let (non_blocking, guard) = tracing_appender::non_blocking(appender);
        let subscriber = build_subscriber(non_blocking, "info").expect("subscriber should build");

        let secret = Redacted::new("NeverWriteThisPassword");
        tracing::subscriber::with_default(subscriber, || {
            tracing::info!(
                event = "startup",
                secret = %secret,
                "c-connect logger initialized"
            );
        });
        drop(guard);

        let entries: Vec<PathBuf> = fs::read_dir(&config.log_dir)
            .expect("log dir should exist")
            .map(|entry| entry.expect("dir entry").path())
            .collect();

        assert_eq!(entries.len(), 1, "expected exactly one rotated log file");
        let file_name = entries[0]
            .file_name()
            .and_then(|name| name.to_str())
            .expect("valid filename");
        assert!(file_name.starts_with("c-connect-test"));

        let content = fs::read_to_string(&entries[0]).expect("log file should be readable");
        assert!(content.contains("c-connect logger initialized"));
        assert!(content.contains(REDACTED_PLACEHOLDER));
        assert!(!content.contains("NeverWriteThisPassword"));
    }
}
