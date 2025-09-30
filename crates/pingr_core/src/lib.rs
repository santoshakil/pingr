#![no_std]
#![forbid(unsafe_code)]

#[cfg(feature = "alloc")]
extern crate alloc;

#[cfg(feature = "std")]
extern crate std;

mod error;
mod icmp;
mod checksum;
mod stats;

pub use error::{Error, Result};
pub use icmp::{Icmpv4Packet, Icmpv6Packet, IcmpType, EchoRequest, EchoReply};
pub use checksum::{checksum_v4, checksum_v6};
pub use stats::Stats;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum IpVersion {
    V4 = 4,
    V6 = 6,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ProbeMode {
    Icmpv4 = 1,
    Icmpv6 = 2,
    TcpFallback = 3,
    UdpFallback = 4,
}