use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EventKind {
    GameAdded,
    GameRemoved,
    GameLaunched,
    GameStopped,
    DownloadStarted,
    DownloadCompleted,
    DownloadFailed,
    SettingsChanged,
    GameCheckAlert,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LaunchyEvent {
    pub kind: EventKind,
    pub message: String,
    pub created_at: DateTime<Utc>,
}

impl LaunchyEvent {
    pub fn new(kind: EventKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
            created_at: Utc::now(),
        }
    }
}
