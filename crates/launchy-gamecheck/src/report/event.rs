use crate::diagnostic::{DiagnosticEvent, Severity};
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct ReportEvent {
    pub timestamp: i64,
    pub game_id: String,
    pub pid: u32,
    pub kind: String,
    pub severity: Option<Severity>,
    pub code: Option<String>,
    pub message: String,
}

impl ReportEvent {
    pub fn new(
        game_id: impl Into<String>,
        pid: u32,
        kind: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            timestamp: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|duration| duration.as_secs() as i64)
                .unwrap_or_default(),
            game_id: game_id.into(),
            pid,
            kind: kind.into(),
            severity: None,
            code: None,
            message: message.into(),
        }
    }

    pub fn diagnostic(
        game_id: &str,
        pid: u32,
        event: &DiagnosticEvent,
        severity: Severity,
    ) -> Self {
        let mut report = Self::new(game_id, pid, "diagnostic", event.message.clone());
        report.severity = Some(severity);
        report.code = Some(event.code.clone());
        report
    }
}
