use crate::model::{Executable, Game, LibraryStats};
use crate::repository::GameRepository;
use crate::Result;
use std::sync::Arc;
use uuid::Uuid;

#[derive(Clone)]
pub struct LibraryService {
    repository: Arc<dyn GameRepository>,
}

impl LibraryService {
    pub fn new(repository: Arc<dyn GameRepository>) -> Self {
        Self { repository }
    }

    pub fn list(&self) -> Result<Vec<Game>> {
        self.repository.list()
    }

    pub fn get(&self, id: Uuid) -> Result<Game> {
        self.repository
            .list()?
            .into_iter()
            .find(|game| game.id == id)
            .ok_or_else(|| crate::LaunchyError::GameNotFound(id.to_string()))
    }

    pub fn add_local(
        &self,
        title: impl Into<String>,
        executable: impl Into<String>,
    ) -> Result<Game> {
        let title = title.into();
        if title.trim().is_empty() {
            return Err(crate::LaunchyError::InvalidInput(
                "game title is empty".into(),
            ));
        }
        let executable = Executable::new(executable)?;
        let game = Game::local(title, executable.path);
        self.repository.save(&game)?;
        Ok(game)
    }

    pub fn add_remote(
        &self,
        title: impl Into<String>,
        remote_id: impl Into<String>,
    ) -> Result<Game> {
        let title = title.into();
        let remote_id = remote_id.into();
        if title.trim().is_empty() {
            return Err(crate::LaunchyError::InvalidInput(
                "game title is empty".into(),
            ));
        }
        crate::util::validate_remote_id(&remote_id)?;
        let game = Game::remote(title, remote_id);
        self.repository.save(&game)?;
        Ok(game)
    }

    pub fn save(&self, game: &Game) -> Result<()> {
        self.repository.save(game)
    }

    pub fn remove(&self, id: Uuid) -> Result<()> {
        self.repository.delete(id)
    }

    pub fn stats(&self) -> Result<LibraryStats> {
        Ok(crate::model::Library::from(self.list()?).stats())
    }
}
