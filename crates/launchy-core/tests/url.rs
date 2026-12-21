use launchy_core::util::{game_url, validate_file_name, validate_remote_id};

#[test]
fn game_url_uses_the_expected_route() {
    assert_eq!(
        game_url("https://games.launchy.vynora.fr/", "hades-2").unwrap(),
        "https://games.launchy.vynora.fr/game/hades-2"
    );
}

#[test]
fn invalid_paths_are_rejected() {
    assert!(validate_remote_id("../secret").is_err());
    assert!(validate_file_name("../secret").is_err());
    assert!(validate_file_name("game.zip").is_ok());
}
