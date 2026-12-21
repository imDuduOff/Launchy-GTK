use crate::context::Context;
use launchy_core::{LaunchyError, Result};

pub fn run(_context: &Context, executable: String, args: Vec<String>) -> Result<()> {
    let event = launchy_gamecheck::launch_and_monitor(
        &executable,
        &args,
        launchy_gamecheck::GameCheckConfig::default(),
    )
    .map_err(|error| LaunchyError::Process(error.to_string()))?;
    println!("{}", serde_json::to_string_pretty(&event)?);
    Ok(())
}
