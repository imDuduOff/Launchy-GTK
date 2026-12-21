use super::actions::stop_child;
use super::severity::classify;
use crate::config::GameCheckConfig;
use crate::error::Result;
use crate::events::{Action, HealthSample, MonitorEvent, Severity};
use crate::platform::PlatformSampler;
use crate::sampler::SampleProvider;
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::Duration;

pub struct GameMonitor {
    child: Child,
    config: GameCheckConfig,
    sampler: PlatformSampler,
}

impl GameMonitor {
    pub fn new(child: Child, config: GameCheckConfig) -> Result<Self> {
        config.validate()?;
        Ok(Self {
            child,
            config,
            sampler: PlatformSampler::new(),
        })
    }

    pub fn pid(&self) -> u32 {
        self.child.id()
    }

    pub fn poll(&mut self) -> Result<MonitorEvent> {
        let pid = self.child.id();
        if let Some(status) = self.child.try_wait()? {
            let (severity, action) = if status.success() {
                (Severity::Minimal, Action::Observe)
            } else {
                (Severity::Moderate, Action::Notify)
            };
            return Ok(MonitorEvent::new(
                pid,
                severity,
                action,
                format!("process exited with {status}"),
                true,
            ));
        }
        let sample = self
            .sampler
            .sample(pid)
            .unwrap_or_else(|_| HealthSample::io_error(pid));
        let (severity, action) = classify(&sample, &self.config);
        let should_stop = matches!(action, Action::StopGame | Action::StopGameAndAlert);
        if should_stop {
            stop_child(
                &mut self.child,
                Duration::from_millis(self.config.grace_period_ms),
            )?;
        }
        let finished = should_stop || self.child.try_wait()?.is_some();
        let message: String = match severity {
            Severity::Minimal => "process health is nominal".into(),
            Severity::Moderate => "moderate resource usage detected".into(),
            Severity::Critical => "critical health event detected".into(),
        };
        Ok(MonitorEvent::new(pid, severity, action, message, finished))
    }

    pub fn run(mut self) -> Result<MonitorEvent> {
        loop {
            let event = self.poll()?;
            if event.finished {
                return Ok(event);
            }
            thread::sleep(Duration::from_millis(self.config.interval_ms));
        }
    }
}

pub fn launch_and_monitor(
    program: &str,
    args: &[String],
    config: GameCheckConfig,
) -> Result<MonitorEvent> {
    let mut command = Command::new(program);
    command.args(args);
    command.stdin(Stdio::null());
    command.stdout(Stdio::null());
    command.stderr(Stdio::null());
    let child = command.spawn()?;
    GameMonitor::new(child, config)?.run()
}
