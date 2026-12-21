use crate::config::MonitorConfig;
use crate::diagnostic::Severity;

#[derive(Clone, Debug, Default)]
pub struct SessionState {
    pub diagnostic_count: u64,
    pub stop_requested: bool,
    pub launch_blocked: bool,
    pub last_severity: Option<Severity>,
}

impl SessionState {
    pub fn register(&mut self, severity: Severity, config: &MonitorConfig) -> bool {
        self.diagnostic_count = self.diagnostic_count.saturating_add(1);
        self.last_severity = Some(severity);
        if severity == Severity::Critical {
            self.launch_blocked = true;
        }
        let should_stop = config.should_stop(severity);
        if should_stop {
            self.stop_requested = true;
        }
        should_stop
    }
}
