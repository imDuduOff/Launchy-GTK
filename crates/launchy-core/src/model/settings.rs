use super::Wallpaper;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    #[default]
    System,
    Dark,
    Light,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GameCheckSettings {
    pub enabled: bool,
    pub interval_ms: u64,
    pub moderate_cpu_percent: f32,
    pub critical_cpu_percent: f32,
    pub moderate_memory_bytes: u64,
    pub critical_memory_bytes: u64,
    pub stop_on_moderate: bool,
    pub stop_on_critical: bool,
}

impl Default for GameCheckSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            interval_ms: 1000,
            moderate_cpu_percent: 85.0,
            critical_cpu_percent: 98.0,
            moderate_memory_bytes: 4_000_000_000,
            critical_memory_bytes: 8_000_000_000,
            stop_on_moderate: false,
            stop_on_critical: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    pub onboarded: bool,
    pub wallpaper: Wallpaper,
    pub theme: Theme,
    pub download_dir: String,
    pub launch_args: Vec<String>,
    pub gamecheck: GameCheckSettings,
}

impl Default for Settings {
    fn default() -> Self {
        let home = dirs::home_dir().unwrap_or_default();
        Self {
            onboarded: false,
            wallpaper: Wallpaper::default(),
            theme: Theme::default(),
            download_dir: home.join("LaunchyGames").to_string_lossy().into_owned(),
            launch_args: Vec::new(),
            gamecheck: GameCheckSettings::default(),
        }
    }
}

impl Settings {
    pub fn validate(&self) -> crate::Result<()> {
        if self.gamecheck.interval_ms < 250 {
            return Err(crate::LaunchyError::InvalidInput(
                "gamecheck interval must be at least 250 ms".into(),
            ));
        }
        if self.gamecheck.moderate_cpu_percent <= 0.0
            || self.gamecheck.critical_cpu_percent <= self.gamecheck.moderate_cpu_percent
        {
            return Err(crate::LaunchyError::InvalidInput(
                "invalid CPU thresholds".into(),
            ));
        }
        if self.gamecheck.critical_memory_bytes <= self.gamecheck.moderate_memory_bytes {
            return Err(crate::LaunchyError::InvalidInput(
                "invalid memory thresholds".into(),
            ));
        }
        if self.download_dir.trim().is_empty() {
            return Err(crate::LaunchyError::InvalidInput(
                "download directory is empty".into(),
            ));
        }
        Ok(())
    }
}
