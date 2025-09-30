use pingr_core::{Error, Result, ProbeMode};
use std::net::IpAddr;
use std::time::Duration;

mod unix_sys;
mod fallback;

#[cfg(windows)]
mod windows_icmp;

#[derive(Clone)]
pub struct Config {
    pub timeout: Duration,
    pub ttl: u8,
    pub payload_size: usize,
    pub fallback_port: u16,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            timeout: Duration::from_secs(5),
            ttl: 64,
            payload_size: 32,
            fallback_port: 443,
        }
    }
}

pub trait ProbeDriver: Send {
    fn probe(&mut self, target: IpAddr, id: u16, seq: u16) -> Result<ProbeResult>;
    fn mode(&self) -> ProbeMode;
}

#[derive(Debug, Clone)]
pub struct ProbeResult {
    pub seq: u16,
    pub rtt_us: u32,
    pub ttl: u8,
    pub mode: ProbeMode,
}

pub fn create_prober(target: IpAddr, config: &Config) -> Result<Box<dyn ProbeDriver>> {
    #[cfg(unix)]
    {
        match unix_sys::UnixProber::new(target, config) {
            Ok(p) => return Ok(Box::new(p)),
            Err(Error::PermissionDenied) => {},
            Err(e) => return Err(e),
        }
    }

    #[cfg(windows)]
    {
        return Ok(Box::new(windows_icmp::WindowsProber::new(target, config)?));
    }

    Ok(Box::new(fallback::TcpProber::new(target, config)?))
}

pub const VERSION: &str = env!("CARGO_PKG_VERSION");