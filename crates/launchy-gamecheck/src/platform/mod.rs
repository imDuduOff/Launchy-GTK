#[cfg(target_os = "linux")]
pub mod linux;
#[cfg(target_os = "macos")]
pub mod macos;
#[cfg(target_os = "windows")]
pub mod windows;

#[cfg(target_os = "linux")]
pub use linux::LinuxSampler as PlatformSampler;
#[cfg(target_os = "macos")]
pub use macos::MacosSampler as PlatformSampler;
#[cfg(target_os = "windows")]
pub use windows::WindowsSampler as PlatformSampler;

#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
compile_error!("Launchy GameCheck supports Linux, Windows and macOS");
