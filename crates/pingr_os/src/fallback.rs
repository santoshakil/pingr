use pingr_core::{Error, Result, ProbeMode};
use crate::{Config, ProbeDriver, ProbeResult};
use std::net::{IpAddr, SocketAddr, TcpStream};
use std::time::Instant;

pub struct TcpProber {
    target: SocketAddr,
    config: Config,
}

impl TcpProber {
    pub fn new(target: IpAddr, config: &Config) -> Result<Self> {
        Ok(Self {
            target: SocketAddr::new(target, config.fallback_port),
            config: config.clone(),
        })
    }
}

impl ProbeDriver for TcpProber {
    fn probe(&mut self, _target: IpAddr, _id: u16, seq: u16) -> Result<ProbeResult> {
        let start = Instant::now();

        match TcpStream::connect_timeout(&self.target, self.config.timeout) {
            Ok(_) => {
                let rtt = start.elapsed();
                Ok(ProbeResult {
                    seq,
                    rtt_us: rtt.as_micros() as u32,
                    ttl: 0,
                    mode: ProbeMode::TcpFallback,
                })
            }
            Err(e) => {
                match e.kind() {
                    std::io::ErrorKind::TimedOut => Err(Error::Timeout),
                    std::io::ErrorKind::PermissionDenied => Err(Error::PermissionDenied),
                    std::io::ErrorKind::ConnectionRefused => {
                        let rtt = start.elapsed();
                        Ok(ProbeResult {
                            seq,
                            rtt_us: rtt.as_micros() as u32,
                            ttl: 0,
                            mode: ProbeMode::TcpFallback,
                        })
                    }
                    _ => Err(Error::Unknown),
                }
            }
        }
    }

    fn mode(&self) -> ProbeMode {
        ProbeMode::TcpFallback
    }
}