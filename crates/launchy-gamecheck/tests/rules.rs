use launchy_gamecheck::diagnostic::DiagnosticEvent;
use launchy_gamecheck::MonitorConfig;
use launchy_gamecheck::SessionState;
use launchy_gamecheck::Severity;

#[test]
fn critical_diagnostics_block_launch() {
    let directory = tempfile::tempdir().unwrap();
    let config = MonitorConfig::new(
        "alpha",
        42,
        directory.path().join("events.jsonl"),
        directory.path().join("report.jsonl"),
    );
    let mut state = SessionState::default();
    assert!(state.register(Severity::Critical, &config));
    assert!(state.launch_blocked);
    assert!(state.stop_requested);
}

#[test]
fn minor_can_be_log_only() {
    let directory = tempfile::tempdir().unwrap();
    let mut config = MonitorConfig::new(
        "alpha",
        42,
        directory.path().join("events.jsonl"),
        directory.path().join("report.jsonl"),
    );
    config.stop_on_minor = false;
    let mut state = SessionState::default();
    assert!(!state.register(Severity::Minor, &config));
    assert!(!state.stop_requested);
}

#[test]
fn event_builder_supports_explicit_severity() {
    let event = DiagnosticEvent::new("alpha", "test", "failure").with_severity(Severity::Minor);
    assert_eq!(event.severity, Some(Severity::Minor));
}
