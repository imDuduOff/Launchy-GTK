use launchy_core::model::{Game, Library, Wallpaper};
use launchy_core::repository::MemoryGameRepository;
use launchy_core::service::LibraryService;
use std::sync::Arc;

#[test]
fn library_add_replace_and_remove() {
    let game = Game::remote("Example", "example");
    let id = game.id;
    let mut library = Library::default();
    assert!(library.add(game.clone()));
    assert!(!library.add(game.clone()));
    assert_eq!(library.stats().total, 1);
    assert!(library.replace(game));
    assert!(library.remove(id).is_some());
    assert!(library.games.is_empty());
}

#[test]
fn memory_repository_persists_games() {
    let repository = MemoryGameRepository::new();
    let service = LibraryService::new(Arc::new(repository));
    let game = service.add_remote("Example", "example").unwrap();
    assert_eq!(service.get(game.id).unwrap().title, "Example");
    assert_eq!(Wallpaper::from_slug("aurora"), Some(Wallpaper::Aurora));
}
