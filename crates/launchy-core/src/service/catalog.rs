use crate::model::DownloadRequest;
use crate::util::game_url;
use crate::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CatalogEntry {
    pub id: String,
    pub title: String,
    pub description: String,
    pub file_name: String,
}

#[derive(Debug, Clone)]
pub struct CatalogService {
    base_url: String,
}

impl CatalogService {
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into(),
        }
    }

    pub fn entry_url(&self, entry: &CatalogEntry) -> Result<String> {
        game_url(&self.base_url, &entry.id)
    }

    pub fn download_request(
        &self,
        entry: &CatalogEntry,
        destination_dir: impl Into<String>,
    ) -> Result<DownloadRequest> {
        self.entry_url(entry)?;
        Ok(DownloadRequest::new(
            entry.id.clone(),
            entry.title.clone(),
            entry.file_name.clone(),
            destination_dir,
        ))
    }
}

impl Default for CatalogService {
    fn default() -> Self {
        Self::new("https://games.launchy.vynora.fr")
    }
}
