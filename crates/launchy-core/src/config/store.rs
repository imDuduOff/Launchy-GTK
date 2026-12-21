use super::AppConfig;
use crate::Result;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct ConfigStore {
    path: PathBuf,
}

impl ConfigStore {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn exists(&self) -> bool {
        self.path.is_file()
    }

    pub fn load(&self) -> Result<AppConfig> {
        if !self.exists() {
            return Ok(AppConfig::default());
        }
        let source = std::fs::read_to_string(&self.path)?;
        let config: AppConfig = toml::from_str(&source)?;
        config.validate()?;
        Ok(config)
    }

    pub fn save(&self, config: &AppConfig) -> Result<()> {
        config.validate()?;
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let temporary = self.path.with_extension("toml.tmp");
        std::fs::write(&temporary, toml::to_string_pretty(config)?)?;
        std::fs::rename(temporary, &self.path)?;
        Ok(())
    }
}
