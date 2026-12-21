use crate::error::{GameCheckError, Result};
use crate::events::HealthSample;
use crate::sampler::SampleProvider;
use std::collections::HashMap;
use std::fs;
use std::time::Instant;

#[derive(Debug, Clone)]
struct CpuSample {
    ticks: u64,
    sampled_at: Instant,
}

pub struct LinuxSampler {
    previous: HashMap<u32, CpuSample>,
}

impl LinuxSampler {
    pub fn new() -> Self {
        Self {
            previous: HashMap::new(),
        }
    }

    fn parse(stat: &str, pid: u32) -> Result<(HealthSample, u64)> {
        let closing = stat
            .rfind(')')
            .ok_or_else(|| GameCheckError::Process("invalid proc stat".into()))?;
        let fields = stat[closing + 1..].split_whitespace().collect::<Vec<_>>();
        if fields.len() < 22 {
            return Err(GameCheckError::Process("short proc stat".into()));
        }
        if fields[0] == "Z" {
            return Ok((HealthSample::missing(pid), 0));
        }
        let user_ticks = fields[11]
            .parse::<u64>()
            .map_err(|error| GameCheckError::Process(error.to_string()))?;
        let system_ticks = fields[12]
            .parse::<u64>()
            .map_err(|error| GameCheckError::Process(error.to_string()))?;
        let resident_pages = fields[21]
            .parse::<i64>()
            .map_err(|error| GameCheckError::Process(error.to_string()))?;
        let memory_bytes = resident_pages.max(0) as u64 * 4096;
        let ticks = user_ticks + system_ticks;
        Ok((
            HealthSample {
                pid,
                cpu_percent: 0.0,
                memory_bytes,
                process_missing: false,
                io_error: false,
                exit_code: None,
            },
            ticks,
        ))
    }
}

impl Default for LinuxSampler {
    fn default() -> Self {
        Self::new()
    }
}

impl SampleProvider for LinuxSampler {
    fn sample(&mut self, pid: u32) -> Result<HealthSample> {
        let path = format!("/proc/{pid}/stat");
        let stat = match fs::read_to_string(path) {
            Ok(stat) => stat,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Ok(HealthSample::missing(pid));
            }
            Err(error) => return Err(error.into()),
        };
        let (mut sample, ticks) = Self::parse(&stat, pid)?;
        if sample.process_missing {
            return Ok(sample);
        }
        let now = Instant::now();
        sample.cpu_percent = if let Some(previous) = self.previous.get(&pid) {
            let elapsed = now.duration_since(previous.sampled_at).as_secs_f32();
            if elapsed <= 0.0 {
                0.0
            } else {
                ticks.saturating_sub(previous.ticks) as f32 / elapsed
            }
        } else {
            0.0
        };
        self.previous.insert(
            pid,
            CpuSample {
                ticks,
                sampled_at: now,
            },
        );
        Ok(sample)
    }
}
