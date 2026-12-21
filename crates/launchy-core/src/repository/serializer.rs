use crate::Result;
use serde::de::DeserializeOwned;
use serde::Serialize;
use std::path::Path;

pub fn read_pretty<T: DeserializeOwned>(path: &Path) -> Result<T> {
    super::super::util::fs::read_json(path)
}

pub fn write_pretty<T: Serialize>(path: &Path, value: &T) -> Result<()> {
    super::super::util::fs::write_json(path, value)
}

pub fn to_vec<T: Serialize>(value: &T) -> Result<Vec<u8>> {
    Ok(serde_json::to_vec_pretty(value)?)
}

pub fn from_slice<T: DeserializeOwned>(contents: &[u8]) -> Result<T> {
    Ok(serde_json::from_slice(contents)?)
}
