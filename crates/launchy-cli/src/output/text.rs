use launchy_core::model::Game;

pub fn print_games(games: &[Game]) {
    if games.is_empty() {
        println!("No games in the library.");
        return;
    }
    for game in games {
        println!("{}  {}  {:?}", game.id, game.title, game.status);
    }
}
