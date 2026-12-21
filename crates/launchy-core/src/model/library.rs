use super::stats::LibraryStats;
use super::Game;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Library {
    pub games: Vec<Game>,
}

impl Library {
    pub fn add(&mut self, game: Game) -> bool {
        if self.games.iter().any(|item| item.id == game.id) {
            return false;
        }
        self.games.push(game);
        true
    }

    pub fn replace(&mut self, game: Game) -> bool {
        if let Some(current) = self.games.iter_mut().find(|item| item.id == game.id) {
            *current = game;
            return true;
        }
        self.games.push(game);
        false
    }

    pub fn remove(&mut self, id: Uuid) -> Option<Game> {
        let index = self.games.iter().position(|game| game.id == id)?;
        Some(self.games.remove(index))
    }

    pub fn get(&self, id: Uuid) -> Option<&Game> {
        self.games.iter().find(|game| game.id == id)
    }

    pub fn get_mut(&mut self, id: Uuid) -> Option<&mut Game> {
        self.games.iter_mut().find(|game| game.id == id)
    }

    pub fn stats(&self) -> LibraryStats {
        LibraryStats::from_games(&self.games)
    }
}

impl From<Vec<Game>> for Library {
    fn from(games: Vec<Game>) -> Self {
        Self { games }
    }
}
