use super::{EventTail, SessionState};
use crate::config::MonitorConfig;
use crate::diagnostic::{DiagnosticEvent, DiagnosticRules};
use crate::process::{terminate_cleanly, ProcessControl, SystemProcessControl};
use crate::report::{ReportEvent, ReportSink};
use crate::Result;

pub struct Monitor<C: ProcessControl> {
    config: MonitorConfig,
    control: C,
    tail: EventTail,
    rules: DiagnosticRules,
    state: SessionState,
    report: ReportSink,
}

impl Monitor<SystemProcessControl> {
    pub fn new(config: MonitorConfig) -> Result<Self> {
        Self::with_control(config, SystemProcessControl)
    }
}

impl<C: ProcessControl> Monitor<C> {
    pub fn with_control(config: MonitorConfig, control: C) -> Result<Self> {
        config.validate()?;
        let tail = EventTail::new(config.events_path.clone());
        let report = ReportSink::create(&config.report_path)?;
        Ok(Self {
            config,
            control,
            tail,
            rules: DiagnosticRules,
            state: SessionState::default(),
            report,
        })
    }

    pub fn state(&self) -> &SessionState {
        &self.state
    }

    pub fn run(mut self) -> Result<SessionState> {
        self.report.write(&ReportEvent::new(
            self.config.game_id.clone(),
            self.config.pid,
            "started",
            "GameCheck started",
        ))?;
        while self.control.is_running(self.config.pid)? {
            for line in self.tail.read_new()? {
                let event = parse_event(&line, &self.config.game_id);
                if event.game_id != self.config.game_id {
                    continue;
                }
                let severity = self.rules.classify(&event.message, event.severity);
                self.report.write(&ReportEvent::diagnostic(
                    &self.config.game_id,
                    self.config.pid,
                    &event,
                    severity,
                ))?;
                if severity == crate::Severity::Critical {
                    std::fs::write(
                        &self.config.block_path,
                        format!("game={} severity=critical\n", self.config.game_id),
                    )?;
                    self.report.write(&ReportEvent::new(
                        self.config.game_id.clone(),
                        self.config.pid,
                        "blocked",
                        "future launches are blocked until the block marker is removed",
                    ))?;
                }
                if self.state.register(severity, &self.config) {
                    let outcome = terminate_cleanly(
                        &self.control,
                        self.config.pid,
                        self.config.grace_period,
                        self.config.poll_interval,
                    )?;
                    self.report.write(&ReportEvent::new(
                        self.config.game_id.clone(),
                        self.config.pid,
                        "stopped",
                        format!(
                            "process stop requested: severity={}, forced={}, launch_blocked={}",
                            severity.as_str(),
                            outcome.forced,
                            self.state.launch_blocked
                        ),
                    ))?;
                    return Ok(self.state);
                }
            }
            std::thread::sleep(self.config.poll_interval);
        }
        self.report.write(&ReportEvent::new(
            self.config.game_id.clone(),
            self.config.pid,
            "exited",
            "game process exited",
        ))?;
        Ok(self.state)
    }
}

fn parse_event(line: &str, game_id: &str) -> DiagnosticEvent {
    serde_json::from_str(line)
        .unwrap_or_else(|_| DiagnosticEvent::new(game_id, "invalid_diagnostic", line.to_owned()))
}
