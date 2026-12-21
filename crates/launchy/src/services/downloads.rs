use launchy_core::download::{DownloadClient, DownloadManifest};
use std::path::{Path, PathBuf};

pub struct DownloadService {
    client: DownloadClient,
}

pub struct DownloadedGame {
    pub manifest: DownloadManifest,
    pub path: PathBuf,
}

impl DownloadService {
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            client: DownloadClient::new(base_url),
        }
    }

    pub fn download(&self, id: &str, directory: &Path) -> Result<DownloadedGame, String> {
        let manifest = self
            .client
            .fetch_manifest(id)
            .map_err(|error| error.to_string())?;
        let file_name = format!(
            "{}-{}.package",
            safe_component(&manifest.id),
            safe_component(&manifest.version)
        );
        let path = self
            .client
            .download(&manifest, &directory.join(file_name))
            .map_err(|error| error.to_string())?;
        Ok(DownloadedGame { manifest, path })
    }
}

fn safe_component(value: &str) -> String {
    value
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || matches!(character, '-' | '_') {
                character
            } else {
                '_'
            }
        })
        .collect()
}
