use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Minimal,
    Moderate,
    Critical,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    Observe,
    Notify,
    StopGame,
    StopGameAndAlert,
}

#[derive(Debug, Clone, PartialEq)]
pub struct HealthSample {
    pub pid: u32,
    pub cpu_percent: f32,
    pub memory_bytes: u64,
    pub process_missing: bool,
    pub io_error: bool,
    pub exit_code: Option<i32>,
}

impl HealthSample {
    pub fn running(pid: u32) -> Self {
        Self {
            pid,
            cpu_percent: 0.0,
            memory_bytes: 0,
            process_missing: false,
            io_error: false,
            exit_code: None,
        }
    }

    pub fn missing(pid: u32) -> Self {
        Self {
            process_missing: true,
            ..Self::running(pid)
        }
    }

    pub fn io_error(pid: u32) -> Self {
        Self {
            io_error: true,
            ..Self::running(pid)
        }
    }

    pub fn exited(pid: u32, exit_code: Option<i32>) -> Self {
        Self {
            exit_code,
            ..Self::running(pid)
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MonitorEvent {
    pub timestamp_ms: u64,
    pub pid: u32,
    pub severity: Severity,
    pub action: Action,
    pub message: String,
    pub finished: bool,
}

impl MonitorEvent {
    pub fn new(
        pid: u32,
        severity: Severity,
        action: Action,
        message: impl Into<String>,
        finished: bool,
    ) -> Self {
        let timestamp_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;
        Self {
            timestamp_ms,
            pid,
            severity,
            action,
            message: message.into(),
            finished,
        }
    }
}
