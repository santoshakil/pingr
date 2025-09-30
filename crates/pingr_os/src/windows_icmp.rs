#[cfg(windows)]
use pingr_core::{Error, Result, ProbeMode};
use crate::{Config, ProbeDriver, ProbeResult};
use std::net::IpAddr;

pub struct WindowsProber {
    target: IpAddr,
    config: Config,
}

impl WindowsProber {
    pub fn new(target: IpAddr, config: &Config) -> Result<Self> {
        Ok(Self {
            target,
            config: config.clone(),
        })
    }
}

#[cfg(windows)]
impl ProbeDriver for WindowsProber {
    fn probe(&mut self, _target: IpAddr, _id: u16, seq: u16) -> Result<ProbeResult> {
        Err(Error::Unknown)
    }

    fn mode(&self) -> ProbeMode {
        match self.target {
            IpAddr::V4(_) => ProbeMode::Icmpv4,
            IpAddr::V6(_) => ProbeMode::Icmpv6,
        }
    }
}

#[cfg(not(windows))]
impl ProbeDriver for WindowsProber {
    fn probe(&mut self, _target: IpAddr, _id: u16, seq: u16) -> Result<ProbeResult> {
        Err(Error::Unknown)
    }

    fn mode(&self) -> ProbeMode {
        ProbeMode::Icmpv4
    }
}