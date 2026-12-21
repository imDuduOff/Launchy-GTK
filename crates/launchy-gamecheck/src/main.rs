use launchy_gamecheck::report;
use launchy_gamecheck::{launch_and_monitor, GameCheckConfig, Result, Severity};
use std::process::ExitCode;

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
    let mut config = GameCheckConfig::default();
    let mut arguments = std::env::args().skip(1);
    let mut program = None;
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "--help" | "-h" => {
                println!("Usage: launchy-gamecheck [options] <executable> [args...]");
                println!("Options: --interval-ms <ms> --moderate-cpu <percent> --critical-cpu <percent> --stop-on-moderate");
                return Ok(());
            }
            "--interval-ms" => {
                config.interval_ms = next_value(&mut arguments, &argument)?;
            }
            "--moderate-cpu" => {
                config.moderate_cpu_percent = next_value(&mut arguments, &argument)?;
            }
            "--critical-cpu" => {
                config.critical_cpu_percent = next_value(&mut arguments, &argument)?;
            }
            "--stop-on-moderate" => config.stop_on_moderate = true,
            "--stop-on-critical" => config.stop_on_critical = true,
            _ if program.is_none() => program = Some(argument),
            _ => {
                return Err(launchy_gamecheck::GameCheckError::Process(format!(
                    "unexpected argument: {argument}"
                )))
            }
        }
    }
    let program = program.ok_or_else(|| {
        launchy_gamecheck::GameCheckError::Process("an executable is required".into())
    })?;
    let args = arguments.collect::<Vec<_>>();
    let event = launch_and_monitor(&program, &args, config)?;
    println!("{}", report::json::to_json(&event)?);
    if event.severity == Severity::Critical {
        println!("{}", report::console::format_event(&event));
    }
    Ok(())
}

fn next_value<T>(arguments: &mut impl Iterator<Item = String>, option: &str) -> Result<T>
where
    T: std::str::FromStr,
    T::Err: std::fmt::Display,
{
    let value = arguments.next().ok_or_else(|| {
        launchy_gamecheck::GameCheckError::Process(format!("missing value for {option}"))
    })?;
    value.parse::<T>().map_err(|error| {
        launchy_gamecheck::GameCheckError::Process(format!("invalid value for {option}: {error}"))
    })
}
