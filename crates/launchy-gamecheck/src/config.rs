use crate::{GameCheckError, Result};
use std::path::PathBuf;
use std::time::Duration;

#[derive(Clone, Debug)]
pub struct MonitorConfig {
    pub game_id: String,
    pub pid: u32,
    pub events_path: PathBuf,
    pub report_path: PathBuf,
    pub block_path: PathBuf,
    pub poll_interval: Duration,
    pub grace_period: Duration,
    pub stop_on_minor: bool,
    pub stop_on_moderate: bool,
    pub stop_on_critical: bool,
}

impl MonitorConfig {
    pub fn new(
        game_id: impl Into<String>,
        pid: u32,
        events_path: impl Into<PathBuf>,
        report_path: impl Into<PathBuf>,
    ) -> Self {
        let game_id = game_id.into();
        let report_path = report_path.into();
        let block_path = report_path.with_file_name(format!("{game_id}.blocked"));
        Self {
            game_id,
            pid,
            events_path: events_path.into(),
            report_path,
            block_path,
            poll_interval: Duration::from_millis(250),
            grace_period: Duration::from_secs(5),
            stop_on_minor: true,
            stop_on_moderate: true,
            stop_on_critical: true,
        }
    }

    pub fn validate(&self) -> Result<()> {
        if self.game_id.trim().is_empty() {
            return Err(GameCheckError::Config(
                "the game identifier cannot be empty".to_owned(),
            ));
        }
        if self.pid == 0 {
            return Err(GameCheckError::Config(
                "the process identifier must be positive".to_owned(),
            ));
        }
        if self.poll_interval.is_zero() {
            return Err(GameCheckError::Config(
                "the poll interval must be positive".to_owned(),
            ));
        }
        Ok(())
    }

    pub fn should_stop(&self, severity: crate::Severity) -> bool {
        match severity {
            crate::Severity::Minor => self.stop_on_minor,
            crate::Severity::Moderate => self.stop_on_moderate,
            crate::Severity::Critical => self.stop_on_critical,
        }
    }
}
