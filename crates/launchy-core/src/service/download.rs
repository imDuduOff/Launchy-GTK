use crate::model::{DownloadItem, DownloadRequest};
use crate::util::{fs, game_url, validate_file_name, validate_remote_id};
use crate::{LaunchyError, Result};
use std::fs::File;
use std::io;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct DownloadService {
    base_url: String,
}

impl DownloadService {
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into(),
        }
    }

    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    pub fn url_for(&self, remote_id: &str) -> Result<String> {
        game_url(&self.base_url, remote_id)
    }

    pub fn download(&self, request: &DownloadRequest) -> Result<DownloadItem> {
        validate_remote_id(&request.remote_id)?;
        validate_file_name(&request.file_name)?;
        let url = self.url_for(&request.remote_id)?;
        let item = DownloadItem::queued(request.clone(), url.clone());
        let directory = PathBuf::from(&request.destination_dir);
        fs::ensure_dir(&directory)?;
        let destination = directory.join(&request.file_name);
        let partial = directory.join(format!(".{}.part", request.file_name));
        let result = (|| -> Result<()> {
            let response = ureq::get(&url)
                .call()
                .map_err(|error| LaunchyError::Download(error.to_string()))?;
            let mut reader = response.into_reader();
            let mut file = File::create(&partial)?;
            io::copy(&mut reader, &mut file)?;
            file.sync_all()?;
            std::fs::rename(&partial, &destination)?;
            Ok(())
        })();
        match result {
            Ok(()) => Ok(item.completed()),
            Err(error) => {
                let _ = std::fs::remove_file(&partial);
                Err(error)
            }
        }
    }
}

impl Default for DownloadService {
    fn default() -> Self {
        Self::new("https://games.launchy.vynora.fr")
    }
}
