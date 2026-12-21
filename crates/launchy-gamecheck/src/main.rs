use launchy_gamecheck::{GameCheckError, Monitor, MonitorConfig, Result};
use std::process::ExitCode;
use std::time::Duration;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("launchy-gamecheck: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<()> {
    let mut game_id = None;
    let mut pid = None;
    let mut events = None;
    let mut report = None;
    let mut poll_ms = 250;
    let mut grace_ms = 5_000;
    let mut stop_minor = true;
    let mut stop_moderate = true;
    let mut stop_critical = true;
    let mut args = std::env::args().skip(1);
    while let Some(argument) = args.next() {
        match argument.as_str() {
            "--game-id" => game_id = Some(value(&mut args, "--game-id")?),
            "--pid" => {
                pid = Some(
                    value(&mut args, "--pid")?
                        .parse::<u32>()
                        .map_err(|_| GameCheckError::Config("invalid PID".to_owned()))?,
                )
            }
            "--events" => events = Some(value(&mut args, "--events")?),
            "--report" => report = Some(value(&mut args, "--report")?),
            "--poll-ms" => {
                poll_ms = value(&mut args, "--poll-ms")?
                    .parse::<u64>()
                    .map_err(|_| GameCheckError::Config("invalid poll interval".to_owned()))?
            }
            "--grace-ms" => {
                grace_ms = value(&mut args, "--grace-ms")?
                    .parse::<u64>()
                    .map_err(|_| GameCheckError::Config("invalid grace period".to_owned()))?
            }
            "--no-stop-minor" => stop_minor = false,
            "--no-stop-moderate" => stop_moderate = false,
            "--no-stop-critical" => stop_critical = false,
            "--help" | "-h" => {
                print_usage();
                return Ok(());
            }
            _ => {
                return Err(GameCheckError::Config(format!(
                    "unknown argument {argument}"
                )))
            }
        }
    }
    let config = MonitorConfig::new(
        game_id.ok_or_else(|| GameCheckError::Config("--game-id is required".to_owned()))?,
        pid.ok_or_else(|| GameCheckError::Config("--pid is required".to_owned()))?,
        events.ok_or_else(|| GameCheckError::Config("--events is required".to_owned()))?,
        report.ok_or_else(|| GameCheckError::Config("--report is required".to_owned()))?,
    );
    let config = MonitorConfig {
        poll_interval: Duration::from_millis(poll_ms.max(1)),
        grace_period: Duration::from_millis(grace_ms),
        stop_on_minor: stop_minor,
        stop_on_moderate: stop_moderate,
        stop_on_critical: stop_critical,
        ..config
    };
    config.validate()?;
    Monitor::new(config)?.run()?;
    Ok(())
}

fn value(args: &mut impl Iterator<Item = String>, name: &str) -> Result<String> {
    args.next()
        .ok_or_else(|| GameCheckError::Config(format!("{name} requires a value")))
}

fn print_usage() {
    println!("launchy-gamecheck --game-id ID --pid PID --events FILE --report FILE [--poll-ms MS] [--grace-ms MS]");
}
