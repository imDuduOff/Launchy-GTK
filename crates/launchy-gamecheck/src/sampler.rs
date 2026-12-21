use crate::error::Result;
use crate::events::HealthSample;

pub trait SampleProvider {
    fn sample(&mut self, pid: u32) -> Result<HealthSample>;
}
