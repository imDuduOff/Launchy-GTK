pub mod json;
pub mod memory;
pub mod paths;
pub mod serializer;

use crate::model::{Game, Settings};
use crate::Result;
use uuid::Uuid;

pub use json::{JsonGameRepository, JsonSettingsRepository};
pub use memory::{MemoryGameRepository, MemorySettingsRepository};
pub use paths::LaunchyPaths;

pub trait GameRepository: Send + Sync {
    fn list(&self) -> Result<Vec<Game>>;
    fn save(&self, game: &Game) -> Result<()>;
    fn delete(&self, id: Uuid) -> Result<()>;
}

pub trait SettingsRepository: Send + Sync {
    fn load(&self) -> Result<Settings>;
    fn save(&self, settings: &Settings) -> Result<()>;
}
