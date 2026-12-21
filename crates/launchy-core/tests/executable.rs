use launchy_core::{Game, LaunchRequest};
use std::path::PathBuf;

#[test]
fn launch_request_uses_direct_execution() {
    let directory = tempfile::tempdir().unwrap();
    let executable = directory.path().join("game");
    std::fs::write(&executable, "binary").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut permissions = std::fs::metadata(&executable).unwrap().permissions();
        permissions.set_mode(0o755);
        std::fs::set_permissions(&executable, permissions).unwrap();
    }
    let game = Game::executable("game", "Game", executable.clone());
    let request = LaunchRequest::for_game(&game).unwrap();
    assert_eq!(request.program, executable);
    assert_eq!(request.current_dir, Some(directory.path().to_path_buf()));
}

#[test]
fn downloaded_game_cannot_launch_without_executable() {
    let game = Game::download("game", "Game", "remote");
    assert!(LaunchRequest::for_game(&game).is_err());
}

#[test]
fn missing_path_is_rejected() {
    let game = Game::executable("game", "Game", PathBuf::from("/missing/game"));
    assert!(LaunchRequest::for_game(&game).is_err());
}
