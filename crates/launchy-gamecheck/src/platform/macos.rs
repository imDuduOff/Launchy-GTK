use crate::error::Result;
use crate::events::HealthSample;
use crate::sampler::SampleProvider;

pub struct MacosSampler;

impl MacosSampler {
    pub fn new() -> Self {
        Self
    }
}

impl Default for MacosSampler {
    fn default() -> Self {
        Self::new()
    }
}

impl SampleProvider for MacosSampler {
    fn sample(&mut self, pid: u32) -> Result<HealthSample> {
        let result = unsafe { libc::kill(pid as i32, 0) };
        if result == 0 {
            return Ok(HealthSample::running(pid));
        }
        let error = std::io::Error::last_os_error();
        if error.raw_os_error() == Some(libc::EPERM) {
            Ok(HealthSample::running(pid))
        } else if error.raw_os_error() == Some(libc::ESRCH) {
            Ok(HealthSample::missing(pid))
        } else {
            Err(error.into())
        }
    }
}
