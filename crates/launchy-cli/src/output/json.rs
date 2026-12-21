use launchy_core::Result;
use serde::Serialize;

pub fn write<T: Serialize>(value: &T) -> Result<()> {
    println!("{}", serde_json::to_string_pretty(value)?);
    Ok(())
}
