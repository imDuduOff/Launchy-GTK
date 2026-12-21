use launchy_gamecheck::events::{Action, HealthSample, Severity};
use launchy_gamecheck::monitor::severity::classify;
use launchy_gamecheck::GameCheckConfig;

#[test]
fn nominal_sample_is_minimal() {
    let sample = HealthSample::running(42);
    assert_eq!(
        classify(&sample, &GameCheckConfig::default()),
        (Severity::Minimal, Action::Observe)
    );
}

#[test]
fn high_cpu_is_moderate_without_stop_by_default() {
    let sample = HealthSample {
        cpu_percent: 90.0,
        ..HealthSample::running(42)
    };
    assert_eq!(
        classify(&sample, &GameCheckConfig::default()),
        (Severity::Moderate, Action::Notify)
    );
}

#[test]
fn critical_sample_requests_a_controlled_stop() {
    let sample = HealthSample {
        cpu_percent: 99.0,
        ..HealthSample::running(42)
    };
    assert_eq!(
        classify(&sample, &GameCheckConfig::default()),
        (Severity::Critical, Action::StopGameAndAlert)
    );
}

#[test]
fn moderate_stop_is_opt_in() {
    let config = GameCheckConfig {
        stop_on_moderate: true,
        ..GameCheckConfig::default()
    };
    let sample = HealthSample {
        memory_bytes: config.moderate_memory_bytes,
        ..HealthSample::running(42)
    };
    assert_eq!(
        classify(&sample, &config),
        (Severity::Moderate, Action::StopGame)
    );
}
