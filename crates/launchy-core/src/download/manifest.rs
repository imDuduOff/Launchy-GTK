use crate::{LaunchyError, Result};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct DownloadManifest {
    pub id: String,
    pub title: String,
    pub version: String,
    pub url: String,
    pub sha256: String,
    pub size_bytes: u64,
}

impl DownloadManifest {
    pub fn parse(source: &str) -> Result<Self> {
        let manifest: Self = serde_json::from_str(source)?;
        manifest.validate()?;
        Ok(manifest)
    }

    pub fn validate(&self) -> Result<()> {
        if self.id.trim().is_empty() || self.title.trim().is_empty() {
            return Err(LaunchyError::Download(
                "the manifest identifier and title are required".to_owned(),
            ));
        }
        if !self.url.starts_with("https://") {
            return Err(LaunchyError::Download(
                "the package URL must use HTTPS".to_owned(),
            ));
        }
        if self.size_bytes == 0 {
            return Err(LaunchyError::Download(
                "the package size must be positive".to_owned(),
            ));
        }
        if self.sha256.len() != 64
            || !self
                .sha256
                .chars()
                .all(|character| character.is_ascii_hexdigit())
        {
            return Err(LaunchyError::Download(
                "the manifest contains an invalid SHA-256 digest".to_owned(),
            ));
        }
        Ok(())
    }
}
