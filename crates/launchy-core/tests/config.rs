use launchy_core::{AppConfig, ConfigStore};

#[test]
fn missing_configuration_uses_defaults() {
    let directory = tempfile::tempdir().unwrap();
    let store = ConfigStore::new(directory.path().join("config.toml"));
    let config = store.load().unwrap();
    assert_eq!(config, AppConfig::default());
    assert!(!store.exists());
}

#[test]
fn configuration_round_trip() {
    let directory = tempfile::tempdir().unwrap();
    let store = ConfigStore::new(directory.path().join("nested/config.toml"));
    let config = AppConfig {
        wallpaper: Some(directory.path().join("wallpaper.svg")),
        ..AppConfig::default()
    };
    store.save(&config).unwrap();
    assert_eq!(store.load().unwrap(), config);
}

#[test]
fn insecure_download_endpoint_is_rejected() {
    let directory = tempfile::tempdir().unwrap();
    let store = ConfigStore::new(directory.path().join("config.toml"));
    let config = AppConfig {
        download_base_url: "http://example.invalid/game".to_owned(),
        ..AppConfig::default()
    };
    assert!(store.save(&config).is_err());
}
