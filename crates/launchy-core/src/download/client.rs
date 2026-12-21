use super::DownloadManifest;
use crate::{LaunchyError, Result};
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct DownloadClient {
    base_url: String,
    agent: ureq::Agent,
}

impl DownloadClient {
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into(),
            agent: ureq::AgentBuilder::new().build(),
        }
    }

    pub fn manifest_url(&self, id: &str) -> Result<String> {
        validate_id(id)?;
        if !self.base_url.starts_with("https://") {
            return Err(LaunchyError::Config(
                "the download endpoint must use HTTPS".to_owned(),
            ));
        }
        Ok(format!("{}/{id}", self.base_url.trim_end_matches('/')))
    }

    pub fn fetch_manifest(&self, id: &str) -> Result<DownloadManifest> {
        let url = self.manifest_url(id)?;
        let response = self
            .agent
            .get(&url)
            .call()
            .map_err(|error| LaunchyError::Download(error.to_string()))?;
        let manifest: DownloadManifest = response
            .into_json()
            .map_err(|error| LaunchyError::Download(error.to_string()))?;
        if manifest.id != id {
            return Err(LaunchyError::Download(
                "the manifest identifier does not match the request".to_owned(),
            ));
        }
        manifest.validate()?;
        Ok(manifest)
    }

    pub fn download(&self, manifest: &DownloadManifest, destination: &Path) -> Result<PathBuf> {
        manifest.validate()?;
        if let Some(parent) = destination.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let temporary = destination.with_extension("download.part");
        let result = self.write_package(manifest, &temporary);
        if let Err(error) = result {
            let _ = std::fs::remove_file(&temporary);
            return Err(error);
        }
        std::fs::rename(&temporary, destination)?;
        Ok(destination.to_path_buf())
    }

    fn write_package(&self, manifest: &DownloadManifest, destination: &Path) -> Result<()> {
        let response = self
            .agent
            .get(&manifest.url)
            .call()
            .map_err(|error| LaunchyError::Download(error.to_string()))?;
        let mut reader = response.into_reader();
        let mut file = std::fs::File::create(destination)?;
        let mut hasher = Sha256::new();
        let mut buffer = [0_u8; 16 * 1024];
        let mut total = 0_u64;
        loop {
            let read = reader.read(&mut buffer)?;
            if read == 0 {
                break;
            }
            total = total.saturating_add(read as u64);
            if total > manifest.size_bytes {
                return Err(LaunchyError::Download(
                    "the package exceeds its declared size".to_owned(),
                ));
            }
            hasher.update(&buffer[..read]);
            file.write_all(&buffer[..read])?;
        }
        file.sync_all()?;
        if total != manifest.size_bytes {
            return Err(LaunchyError::Download(format!(
                "expected {} bytes, received {total}",
                manifest.size_bytes
            )));
        }
        let actual = format!("{:x}", hasher.finalize());
        if !actual.eq_ignore_ascii_case(&manifest.sha256) {
            return Err(LaunchyError::Checksum {
                expected: manifest.sha256.clone(),
                actual,
            });
        }
        Ok(())
    }
}

fn validate_id(id: &str) -> Result<()> {
    if id.is_empty()
        || !id
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '-' | '_'))
    {
        return Err(LaunchyError::Download(
            "the game identifier contains unsupported characters".to_owned(),
        ));
    }
    Ok(())
}
