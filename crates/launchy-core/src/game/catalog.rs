use super::Game;
use crate::Result;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Catalog {
    games: BTreeMap<String, Game>,
}

impl Catalog {
    pub fn add(&mut self, game: Game) -> Result<Option<Game>> {
        game.validate()?;
        Ok(self.games.insert(game.id.clone(), game))
    }

    pub fn remove(&mut self, id: &str) -> Option<Game> {
        self.games.remove(id)
    }

    pub fn get(&self, id: &str) -> Option<&Game> {
        self.games.get(id)
    }

    pub fn get_mut(&mut self, id: &str) -> Option<&mut Game> {
        self.games.get_mut(id)
    }

    pub fn iter(&self) -> impl Iterator<Item = &Game> {
        self.games.values()
    }

    pub fn favorites(&self) -> impl Iterator<Item = &Game> {
        self.games.values().filter(|game| game.favorite)
    }

    pub fn len(&self) -> usize {
        self.games.len()
    }

    pub fn is_empty(&self) -> bool {
        self.games.is_empty()
    }

    pub fn set_favorite(&mut self, id: &str, favorite: bool) -> Result<()> {
        let game = self
            .games
            .get_mut(id)
            .ok_or_else(|| crate::LaunchyError::InvalidGame(format!("unknown game {id}")))?;
        game.favorite = favorite;
        Ok(())
    }

    pub fn record_launch(&mut self, id: &str, seconds: u64) -> Result<()> {
        let game = self
            .games
            .get_mut(id)
            .ok_or_else(|| crate::LaunchyError::InvalidGame(format!("unknown game {id}")))?;
        game.mark_launched();
        game.play_time_seconds = game.play_time_seconds.saturating_add(seconds);
        Ok(())
    }

    pub fn load(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        if !path.is_file() {
            return Ok(Self::default());
        }
        Ok(serde_json::from_str(&std::fs::read_to_string(path)?)?)
    }

    pub fn save(&self, path: impl AsRef<Path>) -> Result<()> {
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let temporary = path.with_extension("json.tmp");
        std::fs::write(&temporary, serde_json::to_vec_pretty(self)?)?;
        std::fs::rename(temporary, path)?;
        Ok(())
    }
}
