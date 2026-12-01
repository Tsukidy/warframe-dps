//! Logging (server-api.md §12.2): `tracing` + `tracing-subscriber` with an `EnvFilter` (`RUST_LOG` when set, else
//! `log.level`) to stderr in human format, plus a daily rolling file `<data_dir>/logs/warframe-dps.<date>.log` (7 kept)
//! when `log.file` is on. Owner: T11.

use std::path::Path;

use tracing_appender::non_blocking::WorkerGuard;
use tracing_appender::rolling::{RollingFileAppender, Rotation};
use tracing_subscriber::EnvFilter;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

use crate::config::Config;

/// Log files kept (§12.1 `log.file`).
pub const LOG_FILES_KEPT: usize = 7;

/// Keeps the file writer running; flushes the log file when dropped (server-api.md §1.2 step 7).
#[derive(Debug)]
pub struct LogGuard {
    _file: Option<WorkerGuard>,
}

/// The filter: `RUST_LOG` when set and valid, else `level` (an invalid level falls back to `info`).
pub fn filter(level: &str) -> EnvFilter {
    EnvFilter::try_from_default_env()
        .or_else(|_| EnvFilter::try_new(level))
        .unwrap_or_else(|_| EnvFilter::new("info"))
}

/// Installs the global subscriber (once per process; a second call keeps the first subscriber). A log directory that
/// cannot be created disables the file with a warning instead of failing the start.
pub fn init(cfg: &Config, data_dir: &Path) -> LogGuard {
    let stderr = tracing_subscriber::fmt::layer()
        .with_writer(std::io::stderr)
        .with_target(false);
    let (file_layer, guard) = if cfg.log_file {
        match file_appender(&data_dir.join("logs")) {
            Ok(appender) => {
                let (writer, guard) = tracing_appender::non_blocking(appender);
                let layer = tracing_subscriber::fmt::layer()
                    .with_writer(writer)
                    .with_ansi(false);
                (Some(layer), Some(guard))
            }
            Err(e) => {
                eprintln!(
                    "warning: log file disabled: {}: {e}",
                    data_dir.join("logs").display()
                );
                (None, None)
            }
        }
    } else {
        (None, None)
    };
    let _ = tracing_subscriber::registry()
        .with(filter(&cfg.log_level))
        .with(stderr)
        .with(file_layer)
        .try_init();
    LogGuard { _file: guard }
}

fn file_appender(dir: &Path) -> Result<RollingFileAppender, Box<dyn std::error::Error>> {
    std::fs::create_dir_all(dir)?;
    Ok(RollingFileAppender::builder()
        .rotation(Rotation::DAILY)
        .filename_prefix("warframe-dps")
        .filename_suffix("log")
        .max_log_files(LOG_FILES_KEPT)
        .build(dir)?)
}
