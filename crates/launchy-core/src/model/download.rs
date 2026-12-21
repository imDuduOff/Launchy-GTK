use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DownloadStatus {
    Queued,
    Downloading,
    Completed,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DownloadRequest {
    pub remote_id: String,
    pub title: String,
    pub file_name: String,
    pub destination_dir: String,
}

impl DownloadRequest {
    pub fn new(
        remote_id: impl Into<String>,
        title: impl Into<String>,
        file_name: impl Into<String>,
        destination_dir: impl Into<String>,
    ) -> Self {
        Self {
            remote_id: remote_id.into(),
            title: title.into(),
            file_name: file_name.into(),
            destination_dir: destination_dir.into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadItem {
    pub id: Uuid,
    pub request: DownloadRequest,
    pub url: String,
    pub status: DownloadStatus,
    pub progress: f32,
    pub error: Option<String>,
    pub created_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
}

impl DownloadItem {
    pub fn queued(request: DownloadRequest, url: String) -> Self {
        Self {
            id: Uuid::new_v4(),
            request,
            url,
            status: DownloadStatus::Queued,
            progress: 0.0,
            error: None,
            created_at: Utc::now(),
            completed_at: None,
        }
    }

    pub fn completed(mut self) -> Self {
        self.status = DownloadStatus::Completed;
        self.progress = 1.0;
        self.completed_at = Some(Utc::now());
        self
    }

    pub fn failed(mut self, message: impl Into<String>) -> Self {
        self.status = DownloadStatus::Failed;
        self.error = Some(message.into());
        self.completed_at = Some(Utc::now());
        self
    }
}
