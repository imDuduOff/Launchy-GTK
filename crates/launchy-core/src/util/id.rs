use crate::{LaunchyError, Result};
use uuid::Uuid;

pub fn new_id() -> Uuid {
    Uuid::new_v4()
}

pub fn parse_id(value: &str) -> Result<Uuid> {
    Uuid::parse_str(value).map_err(|error| LaunchyError::InvalidInput(error.to_string()))
}
