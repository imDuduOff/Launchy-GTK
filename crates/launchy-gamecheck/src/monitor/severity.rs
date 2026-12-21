use crate::config::GameCheckConfig;
use crate::events::{Action, HealthSample, Severity};

pub fn classify(sample: &HealthSample, config: &GameCheckConfig) -> (Severity, Action) {
    let critical = sample.process_missing
        || sample.io_error
        || sample.cpu_percent >= config.critical_cpu_percent
        || sample.memory_bytes >= config.critical_memory_bytes;
    let moderate = sample.cpu_percent >= config.moderate_cpu_percent
        || sample.memory_bytes >= config.moderate_memory_bytes;
    if critical {
        let action = if config.stop_on_critical {
            Action::StopGameAndAlert
        } else {
            Action::Notify
        };
        (Severity::Critical, action)
    } else if moderate {
        let action = if config.stop_on_moderate {
            Action::StopGame
        } else {
            Action::Notify
        };
        (Severity::Moderate, action)
    } else {
        (Severity::Minimal, Action::Observe)
    }
}
