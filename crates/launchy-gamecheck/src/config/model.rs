use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GameCheckConfig {
    pub interval_ms: u64,
    pub grace_period_ms: u64,
    pub moderate_cpu_percent: f32,
    pub critical_cpu_percent: f32,
    pub moderate_memory_bytes: u64,
    pub critical_memory_bytes: u64,
    pub stop_on_moderate: bool,
    pub stop_on_critical: bool,
}

impl Default for GameCheckConfig {
    fn default() -> Self {
        Self {
            interval_ms: 1000,
            grace_period_ms: 3000,
            moderate_cpu_percent: 85.0,
            critical_cpu_percent: 98.0,
            moderate_memory_bytes: 4_000_000_000,
            critical_memory_bytes: 8_000_000_000,
            stop_on_moderate: false,
            stop_on_critical: true,
        }
    }
}
