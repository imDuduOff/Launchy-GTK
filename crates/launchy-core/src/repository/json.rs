use super::serializer;
use super::{GameRepository, SettingsRepository};
use crate::model::{Game, Library, Settings};
use crate::Result;
use std::path::{Path, PathBuf};
use uuid::Uuid;

pub struct JsonGameRepository {
    path: PathBuf,
}

impl JsonGameRepository {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    fn read_library(&self) -> Result<Library> {
        if !self.path.exists() {
            return Ok(Library::default());
        }
        serializer::read_pretty(&self.path)
    }

    fn write_library(&self, library: &Library) -> Result<()> {
        serializer::write_pretty(&self.path, library)
    }
}

impl GameRepository for JsonGameRepository {
    fn list(&self) -> Result<Vec<Game>> {
        Ok(self.read_library()?.games)
    }

    fn save(&self, game: &Game) -> Result<()> {
        let mut library = self.read_library()?;
        library.replace(game.clone());
        self.write_library(&library)
    }

    fn delete(&self, id: Uuid) -> Result<()> {
        let mut library = self.read_library()?;
        library.remove(id);
        self.write_library(&library)
    }
}

pub struct JsonSettingsRepository {
    path: PathBuf,
}

impl JsonSettingsRepository {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    fn read_settings(&self) -> Result<Settings> {
        if !self.path.exists() {
            return Ok(Settings::default());
        }
        serializer::read_pretty(&self.path)
    }
}

impl SettingsRepository for JsonSettingsRepository {
    fn load(&self) -> Result<Settings> {
        self.read_settings()
    }

    fn save(&self, settings: &Settings) -> Result<()> {
        settings.validate()?;
        serializer::write_pretty(&self.path, settings)
    }
}
