use crate::error::Result;
use crate::events::HealthSample;
use crate::sampler::SampleProvider;

pub struct WindowsSampler;

impl WindowsSampler {
    pub fn new() -> Self {
        Self
    }
}

impl Default for WindowsSampler {
    fn default() -> Self {
        Self::new()
    }
}

impl SampleProvider for WindowsSampler {
    fn sample(&mut self, pid: u32) -> Result<HealthSample> {
        Ok(HealthSample::running(pid))
    }
}
