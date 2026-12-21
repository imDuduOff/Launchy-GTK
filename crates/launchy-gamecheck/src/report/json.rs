use crate::error::Result;
use crate::events::MonitorEvent;
use std::path::Path;

pub fn to_json(event: &MonitorEvent) -> Result<String> {
    Ok(serde_json::to_string_pretty(event)?)
}

pub fn write_json(path: &Path, event: &MonitorEvent) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, to_json(event)?)?;
    Ok(())
}
