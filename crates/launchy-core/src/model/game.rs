use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameSource {
    Local,
    Remote,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameStatus {
    Installed,
    Ready,
    Running,
    Updating,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Game {
    pub id: Uuid,
    pub title: String,
    pub executable: Option<String>,
    pub install_dir: Option<String>,
    pub source: GameSource,
    pub status: GameStatus,
    pub remote_id: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub last_launched_at: Option<DateTime<Utc>>,
    pub playtime_seconds: u64,
    pub last_error: Option<String>,
}

impl Game {
    pub fn local(title: impl Into<String>, executable: impl Into<String>) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            title: title.into(),
            executable: Some(executable.into()),
            install_dir: None,
            source: GameSource::Local,
            status: GameStatus::Installed,
            remote_id: None,
            created_at: now,
            updated_at: now,
            last_launched_at: None,
            playtime_seconds: 0,
            last_error: None,
        }
    }

    pub fn remote(title: impl Into<String>, remote_id: impl Into<String>) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            title: title.into(),
            executable: None,
            install_dir: None,
            source: GameSource::Remote,
            status: GameStatus::Ready,
            remote_id: Some(remote_id.into()),
            created_at: now,
            updated_at: now,
            last_launched_at: None,
            playtime_seconds: 0,
            last_error: None,
        }
    }

    pub fn touch(&mut self) {
        self.updated_at = Utc::now();
    }

    pub fn mark_running(&mut self) {
        self.status = GameStatus::Running;
        self.last_launched_at = Some(Utc::now());
        self.last_error = None;
        self.touch();
    }

    pub fn mark_stopped(&mut self) {
        self.status = GameStatus::Installed;
        self.touch();
    }

    pub fn mark_updating(&mut self) {
        self.status = GameStatus::Updating;
        self.touch();
    }

    pub fn mark_error(&mut self, message: impl Into<String>) {
        self.status = GameStatus::Error;
        self.last_error = Some(message.into());
        self.touch();
    }

    pub fn is_installed(&self) -> bool {
        self.executable.is_some() && self.status != GameStatus::Ready
    }
}
