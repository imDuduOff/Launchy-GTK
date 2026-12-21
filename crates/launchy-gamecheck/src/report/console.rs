use crate::events::{MonitorEvent, Severity};

pub fn format_event(event: &MonitorEvent) -> String {
    let severity = match event.severity {
        Severity::Minimal => "MINIMAL",
        Severity::Moderate => "MODERATE",
        Severity::Critical => "CRITICAL",
    };
    format!(
        "GameCheck [{severity}] pid={} action={:?} message={}",
        event.pid, event.action, event.message
    )
}
