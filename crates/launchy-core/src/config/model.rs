use crate::{LaunchyError, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub const DEFAULT_DOWNLOAD_BASE_URL: &str = "https://games.launchy.vynora.fr/game";

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct AppConfig {
    pub version: u32,
    pub library_dir: PathBuf,
    pub downloads_dir: PathBuf,
    pub wallpaper: Option<PathBuf>,
    pub download_base_url: String,
    pub gamecheck: GameCheckConfig,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct GameCheckConfig {
    pub enabled: bool,
    pub stop_on_minor: bool,
    pub stop_on_moderate: bool,
    pub stop_on_critical: bool,
    pub grace_period_ms: u64,
    pub poll_interval_ms: u64,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            version: 1,
            library_dir: PathBuf::from("Games"),
            downloads_dir: PathBuf::from("Games/Downloads"),
            wallpaper: None,
            download_base_url: DEFAULT_DOWNLOAD_BASE_URL.to_owned(),
            gamecheck: GameCheckConfig::default(),
        }
    }
}

impl Default for GameCheckConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            stop_on_minor: true,
            stop_on_moderate: true,
            stop_on_critical: true,
            grace_period_ms: 5_000,
            poll_interval_ms: 250,
        }
    }
}

impl AppConfig {
    pub fn validate(&self) -> Result<()> {
        if self.version != 1 {
            return Err(LaunchyError::Config(format!(
                "unsupported configuration version {}",
                self.version
            )));
        }
        if self.library_dir.as_os_str().is_empty() {
            return Err(LaunchyError::Config(
                "the library directory cannot be empty".to_owned(),
            ));
        }
        if self.downloads_dir.as_os_str().is_empty() {
            return Err(LaunchyError::Config(
                "the downloads directory cannot be empty".to_owned(),
            ));
        }
        if !self.download_base_url.starts_with("https://") {
            return Err(LaunchyError::Config(
                "the download endpoint must use HTTPS".to_owned(),
            ));
        }
        if self.gamecheck.poll_interval_ms == 0 {
            return Err(LaunchyError::Config(
                "the GameCheck poll interval must be positive".to_owned(),
            ));
        }
        Ok(())
    }
}
