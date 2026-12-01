//! Configuration (server-api.md §12.1): `<config_dir>/warframe-dps/config.toml`, precedence CLI > environment
//! (`WFD_*`) > file > defaults.
//!
//! Owner: T11 (skeleton by T02d). [`Config::load`] reads the file and the environment; the CLI's serve options are
//! applied over the result by [`crate::cli::ServeArgs::apply`].
//!
//! The file uses the key names of §12.1 (`images.fetch` and `log.level` are tables):
//!
//! ```toml
//! port = 7878
//! open_browser = true
//! optimizer_threads = 3
//! interactive_threads = 4
//! mc_runs_default = 1000
//! data_dir = "/home/me/warframe-dps-data"
//! [images]
//! fetch = true
//! [log]
//! level = "info"
//! file = true
//! ```
//!
//! The environment layer is `WFD_` + the key in upper case with `.` replaced by `_` ([`ENV_KEYS`]: `WFD_PORT`,
//! `WFD_OPEN_BROWSER`, `WFD_IMAGES_FETCH` …; the Playwright server target of T12 sets the last two). `data_dir` has no
//! environment variable: `WFD_DATA_DIR` is the build-time input of `wfd-data/build.rs` (the directory the embedded
//! bundle is built from, pipeline.md §8.2), and a shell that builds with it must not move the server's data directory
//! (CONTRACTS.md, T11). Use `--data-dir` or the file.

use std::net::IpAddr;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

use serde::Deserialize;

/// First port tried (server-api.md §1.2 step 4, §12.1).
pub const DEFAULT_PORT: u16 = 7878;

/// Default `eval.mc_runs` of new scenarios (§12.1 `mc_runs_default`).
pub const DEFAULT_MC_RUNS: u32 = 1000;

/// The environment variables of the `WFD_*` layer, with the §12.1 key each sets.
pub const ENV_KEYS: &[(&str, &str)] = &[
    ("WFD_PORT", "port"),
    ("WFD_OPEN_BROWSER", "open_browser"),
    ("WFD_OPTIMIZER_THREADS", "optimizer_threads"),
    ("WFD_INTERACTIVE_THREADS", "interactive_threads"),
    ("WFD_MC_RUNS_DEFAULT", "mc_runs_default"),
    ("WFD_IMAGES_FETCH", "images.fetch"),
    ("WFD_LOG_LEVEL", "log.level"),
    ("WFD_LOG_FILE", "log.file"),
];

/// Server configuration (server-api.md §12.1 keys; `listen` and `bundle` are CLI-only, §1.1).
#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    /// First port tried (`port`, default 7878); 0 = an OS-assigned port.
    pub port: u16,
    /// Address bound instead of loopback (`--listen ADDR`, opt-in LAN use, §1.2 step 4); `None` = loopback.
    pub listen: Option<IpAddr>,
    /// Open the browser on start (`open_browser`, default true; `--no-browser` clears it).
    pub open_browser: bool,
    /// Optimizer pool size (`optimizer_threads`, default max(1, cores − 1), AD-15).
    pub optimizer_threads: usize,
    /// Interactive pool size (`interactive_threads`, default cores, AD-15).
    pub interactive_threads: usize,
    /// Default `eval.mc_runs` in new scenarios (`mc_runs_default`, default 1000).
    pub mc_runs_default: u32,
    /// Bundles, images, logs, cache (`data_dir`); `None` = the platform data directory ([`Config::data_dir`]).
    pub data_dir: Option<PathBuf>,
    /// A bundle file forced at startup (`--bundle FILE`, §1.2 step 2).
    pub bundle: Option<PathBuf>,
    /// Proxy images on first use (`images.fetch`, default true; tests run with false, §10).
    pub images_fetch: bool,
    /// Log filter (`log.level`, default `info`; `RUST_LOG` also honoured).
    pub log_level: String,
    /// Daily rolling log file in `<data_dir>/logs` (`log.file`, default true).
    pub log_file: bool,
}

impl Default for Config {
    fn default() -> Self {
        let cores = std::thread::available_parallelism().map_or(1, NonZeroUsize::get);
        Config {
            port: DEFAULT_PORT,
            listen: None,
            open_browser: true,
            optimizer_threads: cores.saturating_sub(1).max(1),
            interactive_threads: cores,
            mc_runs_default: DEFAULT_MC_RUNS,
            data_dir: None,
            bundle: None,
            images_fetch: true,
            log_level: "info".to_owned(),
            log_file: true,
        }
    }
}

/// A configuration source could not be read.
#[derive(Debug, thiserror::Error, PartialEq)]
pub enum ConfigError {
    /// The file exists but cannot be read.
    #[error("{}: {message}", .path.display())]
    Read {
        /// The file.
        path: PathBuf,
        /// The I/O error text.
        message: String,
    },
    /// The file is not valid TOML or has an unknown key or a value of the wrong type.
    #[error("{}: {message}", .path.display())]
    File {
        /// The file.
        path: PathBuf,
        /// The TOML error text.
        message: String,
    },
    /// An environment variable has a value of the wrong type.
    #[error("environment variable {name}={value:?}: expected {expected}")]
    Env {
        /// The variable.
        name: &'static str,
        /// Its value.
        value: String,
        /// What it should be.
        expected: &'static str,
    },
}

/// The file layout of `config.toml` (every key optional).
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct FileConfig {
    port: Option<u16>,
    open_browser: Option<bool>,
    optimizer_threads: Option<NonZeroUsize>,
    interactive_threads: Option<NonZeroUsize>,
    mc_runs_default: Option<u32>,
    data_dir: Option<PathBuf>,
    images: Option<ImagesFile>,
    log: Option<LogFile>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct ImagesFile {
    fetch: Option<bool>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct LogFile {
    level: Option<String>,
    file: Option<bool>,
}

impl Config {
    /// Defaults, then the configuration file (when it exists), then the `WFD_*` environment (server-api.md §12.1). The
    /// CLI is applied over the result by the caller. `file` is normally [`config_file_path`].
    pub fn load(
        file: Option<&Path>,
        env: impl Fn(&str) -> Option<String>,
    ) -> Result<Config, ConfigError> {
        let mut cfg = Config::default();
        if let Some(path) = file {
            match std::fs::read_to_string(path) {
                Ok(text) => cfg.apply_file(&text, path)?,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => {
                    return Err(ConfigError::Read {
                        path: path.to_owned(),
                        message: e.to_string(),
                    });
                }
            }
        }
        cfg.apply_env(env)?;
        Ok(cfg)
    }

    /// Applies the keys of a `config.toml` text.
    pub fn apply_file(&mut self, text: &str, path: &Path) -> Result<(), ConfigError> {
        let f: FileConfig = toml::from_str(text).map_err(|e| ConfigError::File {
            path: path.to_owned(),
            message: e.to_string(),
        })?;
        if let Some(v) = f.port {
            self.port = v;
        }
        if let Some(v) = f.open_browser {
            self.open_browser = v;
        }
        if let Some(v) = f.optimizer_threads {
            self.optimizer_threads = v.get();
        }
        if let Some(v) = f.interactive_threads {
            self.interactive_threads = v.get();
        }
        if let Some(v) = f.mc_runs_default {
            self.mc_runs_default = v;
        }
        if let Some(v) = f.data_dir {
            self.data_dir = Some(v);
        }
        if let Some(v) = f.images.and_then(|i| i.fetch) {
            self.images_fetch = v;
        }
        if let Some(log) = f.log {
            if let Some(v) = log.level {
                self.log_level = v;
            }
            if let Some(v) = log.file {
                self.log_file = v;
            }
        }
        Ok(())
    }

    /// Applies the `WFD_*` variables of [`ENV_KEYS`] that are set (an empty value counts as unset).
    pub fn apply_env(&mut self, env: impl Fn(&str) -> Option<String>) -> Result<(), ConfigError> {
        for &(name, _) in ENV_KEYS {
            let Some(value) = env(name).filter(|v| !v.trim().is_empty()) else {
                continue;
            };
            let v = value.trim();
            let bad = |expected| ConfigError::Env {
                name,
                value: value.clone(),
                expected,
            };
            match name {
                "WFD_PORT" => self.port = v.parse().map_err(|_| bad("a port number 0-65535"))?,
                "WFD_OPEN_BROWSER" => self.open_browser = parse_bool(v).ok_or_else(|| bad(BOOL))?,
                "WFD_OPTIMIZER_THREADS" => {
                    self.optimizer_threads = parse_threads(v).ok_or_else(|| bad(THREADS))?;
                }
                "WFD_INTERACTIVE_THREADS" => {
                    self.interactive_threads = parse_threads(v).ok_or_else(|| bad(THREADS))?;
                }
                "WFD_MC_RUNS_DEFAULT" => {
                    self.mc_runs_default = v.parse().map_err(|_| bad("a non-negative integer"))?;
                }
                "WFD_IMAGES_FETCH" => self.images_fetch = parse_bool(v).ok_or_else(|| bad(BOOL))?,
                "WFD_LOG_LEVEL" => v.clone_into(&mut self.log_level),
                "WFD_LOG_FILE" => self.log_file = parse_bool(v).ok_or_else(|| bad(BOOL))?,
                _ => unreachable!("every ENV_KEYS entry is matched"),
            }
        }
        Ok(())
    }

    /// The data directory: `data_dir`, else the platform data directory (`directories::ProjectDirs`, e.g.
    /// `~/.local/share/warframe-dps`), else `./warframe-dps-data` when the platform has none.
    pub fn data_dir(&self) -> PathBuf {
        self.data_dir.clone().unwrap_or_else(|| {
            project_dirs().map_or_else(
                || PathBuf::from("warframe-dps-data"),
                |p| p.data_dir().to_owned(),
            )
        })
    }
}

const BOOL: &str = "true or false";
const THREADS: &str = "an integer of at least 1";

fn parse_bool(v: &str) -> Option<bool> {
    match v.to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" | "on" => Some(true),
        "false" | "0" | "no" | "off" => Some(false),
        _ => None,
    }
}

fn parse_threads(v: &str) -> Option<usize> {
    v.parse::<NonZeroUsize>().ok().map(NonZeroUsize::get)
}

fn project_dirs() -> Option<directories::ProjectDirs> {
    directories::ProjectDirs::from("", "", "warframe-dps")
}

/// `<config_dir>/warframe-dps/config.toml` (`directories::ProjectDirs`; on Linux `$XDG_CONFIG_HOME` or
/// `~/.config`), or `None` when the platform has no home directory.
pub fn config_file_path() -> Option<PathBuf> {
    project_dirs().map(|p| p.config_dir().join("config.toml"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn env(vars: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> + use<> {
        let map: BTreeMap<String, String> = vars
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect();
        move |k| map.get(k).cloned()
    }

    #[test]
    fn defaults_follow_section_12_1() {
        let c = Config::default();
        assert_eq!(c.port, 7878);
        assert!(c.open_browser && c.images_fetch && c.log_file);
        assert_eq!(c.mc_runs_default, 1000);
        assert_eq!(c.log_level, "info");
        assert!(c.listen.is_none() && c.data_dir.is_none() && c.bundle.is_none());
        let cores = std::thread::available_parallelism().map_or(1, NonZeroUsize::get);
        assert_eq!(c.interactive_threads, cores);
        assert_eq!(c.optimizer_threads, (cores - 1).max(1));
    }

    #[test]
    fn file_then_environment() {
        let dir = std::env::temp_dir().join(format!("wfd-server-config-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.toml");
        std::fs::write(
            &path,
            "port = 9000\noptimizer_threads = 2\ndata_dir = \"/srv/wfd\"\n[images]\nfetch = false\n\
             [log]\nlevel = \"debug\"\nfile = false\n",
        )
        .unwrap();
        let c = Config::load(Some(&path), env(&[])).unwrap();
        assert_eq!(c.port, 9000);
        assert_eq!(c.optimizer_threads, 2);
        assert_eq!(c.data_dir.as_deref(), Some(Path::new("/srv/wfd")));
        assert!(!c.images_fetch && !c.log_file);
        assert_eq!(c.log_level, "debug");
        // The environment wins over the file.
        let c = Config::load(
            Some(&path),
            env(&[
                ("WFD_PORT", "9100"),
                ("WFD_IMAGES_FETCH", "true"),
                ("WFD_OPEN_BROWSER", "false"),
                ("WFD_INTERACTIVE_THREADS", "3"),
                ("WFD_MC_RUNS_DEFAULT", "250"),
                ("WFD_LOG_FILE", "on"),
                ("WFD_LOG_LEVEL", "warn"),
                // Not a configuration variable (module doc).
                ("WFD_DATA_DIR", "data/fixtures/mini"),
            ]),
        )
        .unwrap();
        assert_eq!(c.port, 9100);
        assert!(c.images_fetch && !c.open_browser && c.log_file);
        assert_eq!(c.interactive_threads, 3);
        assert_eq!(c.mc_runs_default, 250);
        assert_eq!(c.log_level, "warn");
        assert_eq!(c.data_dir.as_deref(), Some(Path::new("/srv/wfd")));
        // A missing file is not an error.
        let missing = dir.join("absent.toml");
        assert_eq!(
            Config::load(Some(&missing), env(&[])).unwrap(),
            Config::default()
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn bad_values_are_errors() {
        let mut c = Config::default();
        assert!(matches!(
            c.apply_file("port = \"x\"", Path::new("c.toml")),
            Err(ConfigError::File { .. })
        ));
        assert!(c.apply_file("unknown = 1", Path::new("c.toml")).is_err());
        assert!(
            c.apply_file("optimizer_threads = 0", Path::new("c.toml"))
                .is_err()
        );
        for (name, value) in [
            ("WFD_PORT", "70000"),
            ("WFD_OPEN_BROWSER", "maybe"),
            ("WFD_OPTIMIZER_THREADS", "0"),
        ] {
            let err = c.apply_env(env(&[(name, value)])).unwrap_err();
            assert!(err.to_string().contains(name), "{err}");
        }
        // Empty values count as unset.
        c.apply_env(env(&[("WFD_PORT", "")])).unwrap();
        assert_eq!(c.port, DEFAULT_PORT);
    }

    #[test]
    fn data_dir_defaults_to_the_platform_directory() {
        let c = Config {
            data_dir: Some(PathBuf::from("/tmp/x")),
            ..Config::default()
        };
        assert_eq!(c.data_dir(), PathBuf::from("/tmp/x"));
        let d = Config::default().data_dir();
        assert!(
            d.ends_with("warframe-dps") || d.ends_with("warframe-dps-data"),
            "{d:?}"
        );
        assert!(config_file_path().is_none_or(|p| p.ends_with("warframe-dps/config.toml")));
    }
}
