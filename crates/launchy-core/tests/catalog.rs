use launchy_core::{Catalog, Game};
use std::path::PathBuf;

fn game(id: &str) -> Game {
    Game::executable(id, id, PathBuf::from(format!("/games/{id}")))
}

#[test]
fn catalog_stores_and_favorites_games() {
    let mut catalog = Catalog::default();
    catalog.add(game("alpha")).unwrap();
    catalog.add(game("beta")).unwrap();
    catalog.set_favorite("beta", true).unwrap();
    assert_eq!(catalog.len(), 2);
    assert_eq!(catalog.favorites().count(), 1);
    assert_eq!(catalog.remove("alpha").unwrap().id, "alpha");
}

#[test]
fn catalog_persists_as_json() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("catalog.json");
    let mut catalog = Catalog::default();
    catalog.add(game("alpha")).unwrap();
    catalog.save(&path).unwrap();
    let loaded = Catalog::load(path).unwrap();
    assert_eq!(loaded.len(), 1);
    assert_eq!(loaded.get("alpha").unwrap().title, "alpha");
}
