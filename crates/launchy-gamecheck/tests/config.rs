use launchy_gamecheck::GameCheckConfig;

#[test]
fn invalid_interval_is_rejected() {
    let config = GameCheckConfig {
        interval_ms: 0,
        ..GameCheckConfig::default()
    };
    assert!(config.validate().is_err());
}

#[test]
fn default_config_is_valid() {
    assert!(GameCheckConfig::default().validate().is_ok());
}
