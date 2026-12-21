use crate::{LaunchyError, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum GameKind {
    Executable,
    Download,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct Game {
    pub id: String,
    pub title: String,
    pub kind: GameKind,
    pub executable: Option<PathBuf>,
    pub remote_id: Option<String>,
    pub favorite: bool,
    pub installed: bool,
    pub play_time_seconds: u64,
    pub last_played: Option<i64>,
}

impl Game {
    pub fn executable(id: impl Into<String>, title: impl Into<String>, path: PathBuf) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            kind: GameKind::Executable,
            executable: Some(path),
            remote_id: None,
            favorite: false,
            installed: true,
            play_time_seconds: 0,
            last_played: None,
        }
    }

    pub fn download(
        id: impl Into<String>,
        title: impl Into<String>,
        remote_id: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            kind: GameKind::Download,
            executable: None,
            remote_id: Some(remote_id.into()),
            favorite: false,
            installed: false,
            play_time_seconds: 0,
            last_played: None,
        }
    }

    pub fn validate(&self) -> Result<()> {
        if self.id.trim().is_empty() {
            return Err(LaunchyError::InvalidGame(
                "the identifier is empty".to_owned(),
            ));
        }
        if self.title.trim().is_empty() {
            return Err(LaunchyError::InvalidGame("the title is empty".to_owned()));
        }
        match self.kind {
            GameKind::Executable if self.executable.is_none() => {
                return Err(LaunchyError::InvalidGame(
                    "a local executable requires a path".to_owned(),
                ));
            }
            GameKind::Download if self.remote_id.as_deref().unwrap_or_default().is_empty() => {
                return Err(LaunchyError::InvalidGame(
                    "a downloaded game requires a remote identifier".to_owned(),
                ));
            }
            _ => {}
        }
        Ok(())
    }

    pub fn mark_launched(&mut self) {
        self.last_played = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_secs() as i64)
            .ok();
    }
}
