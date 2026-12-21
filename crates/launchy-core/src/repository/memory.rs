use super::{GameRepository, SettingsRepository};
use crate::model::{Game, Library, Settings};
use crate::{LaunchyError, Result};
use std::sync::RwLock;
use uuid::Uuid;

pub struct MemoryGameRepository {
    library: RwLock<Library>,
}

impl MemoryGameRepository {
    pub fn new() -> Self {
        Self {
            library: RwLock::new(Library::default()),
        }
    }
}

impl Default for MemoryGameRepository {
    fn default() -> Self {
        Self::new()
    }
}

impl GameRepository for MemoryGameRepository {
    fn list(&self) -> Result<Vec<Game>> {
        let library = self
            .library
            .read()
            .map_err(|_| LaunchyError::State("library lock poisoned".into()))?;
        Ok(library.games.clone())
    }

    fn save(&self, game: &Game) -> Result<()> {
        let mut library = self
            .library
            .write()
            .map_err(|_| LaunchyError::State("library lock poisoned".into()))?;
        library.replace(game.clone());
        Ok(())
    }

    fn delete(&self, id: Uuid) -> Result<()> {
        let mut library = self
            .library
            .write()
            .map_err(|_| LaunchyError::State("library lock poisoned".into()))?;
        library.remove(id);
        Ok(())
    }
}

pub struct MemorySettingsRepository {
    settings: RwLock<Settings>,
}

impl MemorySettingsRepository {
    pub fn new(settings: Settings) -> Self {
        Self {
            settings: RwLock::new(settings),
        }
    }
}

impl Default for MemorySettingsRepository {
    fn default() -> Self {
        Self::new(Settings::default())
    }
}

impl SettingsRepository for MemorySettingsRepository {
    fn load(&self) -> Result<Settings> {
        let settings = self
            .settings
            .read()
            .map_err(|_| LaunchyError::State("settings lock poisoned".into()))?;
        Ok(settings.clone())
    }

    fn save(&self, settings: &Settings) -> Result<()> {
        let mut current = self
            .settings
            .write()
            .map_err(|_| LaunchyError::State("settings lock poisoned".into()))?;
        *current = settings.clone();
        Ok(())
    }
}
