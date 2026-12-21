use super::Severity;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct DiagnosticEvent {
    pub game_id: String,
    pub code: String,
    pub message: String,
    #[serde(default)]
    pub severity: Option<Severity>,
}

impl DiagnosticEvent {
    pub fn new(
        game_id: impl Into<String>,
        code: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            game_id: game_id.into(),
            code: code.into(),
            message: message.into(),
            severity: None,
        }
    }

    pub fn with_severity(mut self, severity: Severity) -> Self {
        self.severity = Some(severity);
        self
    }
}
