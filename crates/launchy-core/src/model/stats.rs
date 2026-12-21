use super::{Game, GameSource, GameStatus};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LibraryStats {
    pub total: usize,
    pub installed: usize,
    pub running: usize,
    pub remote: usize,
    pub playtime_seconds: u64,
}

impl LibraryStats {
    pub fn from_games(games: &[Game]) -> Self {
        Self {
            total: games.len(),
            installed: games.iter().filter(|game| game.is_installed()).count(),
            running: games
                .iter()
                .filter(|game| game.status == GameStatus::Running)
                .count(),
            remote: games
                .iter()
                .filter(|game| game.source == GameSource::Remote)
                .count(),
            playtime_seconds: games.iter().map(|game| game.playtime_seconds).sum(),
        }
    }
}
