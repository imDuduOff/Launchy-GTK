use launchy_gamecheck::process::ProcessControl;
use launchy_gamecheck::{Monitor, MonitorConfig, Result};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

#[derive(Clone)]
struct FakeControl {
    running: Arc<AtomicBool>,
    terminated: Arc<AtomicBool>,
}

impl ProcessControl for FakeControl {
    fn is_running(&self, _pid: u32) -> Result<bool> {
        Ok(self.running.load(Ordering::SeqCst))
    }

    fn terminate(&self, _pid: u32) -> Result<()> {
        self.terminated.store(true, Ordering::SeqCst);
        self.running.store(false, Ordering::SeqCst);
        Ok(())
    }

    fn kill(&self, _pid: u32) -> Result<()> {
        self.running.store(false, Ordering::SeqCst);
        Ok(())
    }
}

#[test]
fn diagnostic_stops_the_monitored_process() {
    let directory = tempfile::tempdir().unwrap();
    let events = directory.path().join("events.jsonl");
    std::fs::write(
        &events,
        "{\"game_id\":\"alpha\",\"code\":\"crash\",\"message\":\"out of memory\"}\n",
    )
    .unwrap();
    let running = Arc::new(AtomicBool::new(true));
    let terminated = Arc::new(AtomicBool::new(false));
    let control = FakeControl {
        running: running.clone(),
        terminated: terminated.clone(),
    };
    let config = MonitorConfig::new("alpha", 42, events, directory.path().join("report.jsonl"));
    let state = Monitor::with_control(config, control)
        .unwrap()
        .run()
        .unwrap();
    assert!(terminated.load(Ordering::SeqCst));
    assert!(state.stop_requested);
    assert!(!state.launch_blocked);
}

#[test]
fn critical_diagnostic_blocks_future_launches() {
    let directory = tempfile::tempdir().unwrap();
    let events = directory.path().join("events.jsonl");
    std::fs::write(
        &events,
        "{\"game_id\":\"alpha\",\"code\":\"kernel\",\"message\":\"kernel panic\"}\n",
    )
    .unwrap();
    let running = Arc::new(AtomicBool::new(true));
    let control = FakeControl {
        running: running.clone(),
        terminated: Arc::new(AtomicBool::new(false)),
    };
    let config = MonitorConfig::new("alpha", 42, events, directory.path().join("report.jsonl"));
    let block_path = config.block_path.clone();
    let state = Monitor::with_control(config, control)
        .unwrap()
        .run()
        .unwrap();
    assert!(state.launch_blocked);
    assert!(block_path.exists());
}
