use crate::util::fs::ensure_dir;
use crate::{LaunchyError, Result};
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct LaunchyPaths {
    base_dir: PathBuf,
}

impl LaunchyPaths {
    pub fn new() -> Result<Self> {
        let base = dirs::data_dir()
            .ok_or_else(|| LaunchyError::State("no user data directory".into()))?
            .join("launchy");
        Ok(Self { base_dir: base })
    }

    pub fn from_base(base_dir: impl Into<PathBuf>) -> Self {
        Self {
            base_dir: base_dir.into(),
        }
    }

    pub fn base_dir(&self) -> &PathBuf {
        &self.base_dir
    }

    pub fn library_file(&self) -> PathBuf {
        self.base_dir.join("library.json")
    }

    pub fn settings_file(&self) -> PathBuf {
        self.base_dir.join("settings.json")
    }

    pub fn download_dir(&self) -> PathBuf {
        self.base_dir.join("games")
    }

    pub fn ensure(&self) -> Result<()> {
        ensure_dir(&self.base_dir)?;
        ensure_dir(&self.download_dir())?;
        Ok(())
    }
}
