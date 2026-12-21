use super::GameCheckConfig;
use crate::error::{GameCheckError, Result};

impl GameCheckConfig {
    pub fn validate(&self) -> Result<()> {
        if self.interval_ms < 100 {
            return Err(GameCheckError::InvalidConfig(
                "interval must be at least 100 ms".into(),
            ));
        }
        if self.grace_period_ms < 100 {
            return Err(GameCheckError::InvalidConfig(
                "grace period must be at least 100 ms".into(),
            ));
        }
        if self.moderate_cpu_percent <= 0.0
            || self.critical_cpu_percent <= self.moderate_cpu_percent
        {
            return Err(GameCheckError::InvalidConfig(
                "invalid CPU thresholds".into(),
            ));
        }
        if self.critical_memory_bytes <= self.moderate_memory_bytes {
            return Err(GameCheckError::InvalidConfig(
                "invalid memory thresholds".into(),
            ));
        }
        Ok(())
    }
}
