#[cfg(unix)]
use pingr_core::{Error, Result, Icmpv4Packet, Icmpv6Packet, ProbeMode};
use crate::{Config, ProbeDriver, ProbeResult};
use std::net::IpAddr;
use std::os::fd::RawFd;
use std::time::Instant;

pub struct UnixProber {
    fd: RawFd,
    config: Config,
    mode: ProbeMode,
}

impl UnixProber {
    pub fn new(target: IpAddr, config: &Config) -> Result<Self> {
        let (domain, proto, mode) = match target {
            IpAddr::V4(_) => (libc::AF_INET, libc::IPPROTO_ICMP, ProbeMode::Icmpv4),
            IpAddr::V6(_) => (libc::AF_INET6, libc::IPPROTO_ICMPV6, ProbeMode::Icmpv6),
        };

        let fd = unsafe {
            libc::socket(domain, libc::SOCK_DGRAM, proto)
        };

        if fd < 0 {
            return Err(map_errno());
        }

        let timeout = libc::timeval {
            tv_sec: config.timeout.as_secs() as libc::time_t,
            tv_usec: config.timeout.subsec_micros() as libc::suseconds_t,
        };

        unsafe {
            libc::setsockopt(
                fd,
                libc::SOL_SOCKET,
                libc::SO_RCVTIMEO,
                &timeout as *const _ as *const libc::c_void,
                std::mem::size_of::<libc::timeval>() as libc::socklen_t,
            );
            libc::setsockopt(
                fd,
                libc::SOL_SOCKET,
                libc::SO_SNDTIMEO,
                &timeout as *const _ as *const libc::c_void,
                std::mem::size_of::<libc::timeval>() as libc::socklen_t,
            );
        }

        Ok(Self {
            fd,
            config: config.clone(),
            mode,
        })
    }
}

impl Drop for UnixProber {
    fn drop(&mut self) {
        unsafe {
            libc::close(self.fd);
        }
    }
}

impl ProbeDriver for UnixProber {
    fn probe(&mut self, target: IpAddr, id: u16, seq: u16) -> Result<ProbeResult> {
        let mut send_buf = [0u8; 1024];
        let payload = vec![0u8; self.config.payload_size];

        let pkt_len = match target {
            IpAddr::V4(_) => {
                Icmpv4Packet::encode_request(&mut send_buf, id, seq, &payload)?
            }
            IpAddr::V6(v6) => {
                let src = get_local_ipv6()?;
                let dst = v6.octets();
                Icmpv6Packet::encode_request(&mut send_buf, &src, &dst, id, seq, &payload)?
            }
        };

        let start = Instant::now();

        match target {
            IpAddr::V4(v4) => {
                let mut addr: libc::sockaddr_in = unsafe { std::mem::zeroed() };
                addr.sin_family = libc::AF_INET as libc::sa_family_t;
                addr.sin_addr = libc::in_addr { s_addr: u32::from_ne_bytes(v4.octets()) };

                let sent = unsafe {
                    libc::sendto(
                        self.fd,
                        send_buf.as_ptr() as *const libc::c_void,
                        pkt_len,
                        0,
                        &addr as *const _ as *const libc::sockaddr,
                        std::mem::size_of::<libc::sockaddr_in>() as libc::socklen_t,
                    )
                };

                if sent < 0 {
                    return Err(map_errno());
                }

            }
            IpAddr::V6(v6) => {
                let mut addr: libc::sockaddr_in6 = unsafe { std::mem::zeroed() };
                addr.sin6_family = libc::AF_INET6 as libc::sa_family_t;
                addr.sin6_addr = libc::in6_addr { s6_addr: v6.octets() };

                let sent = unsafe {
                    libc::sendto(
                        self.fd,
                        send_buf.as_ptr() as *const libc::c_void,
                        pkt_len,
                        0,
                        &addr as *const _ as *const libc::sockaddr,
                        std::mem::size_of::<libc::sockaddr_in6>() as libc::socklen_t,
                    )
                };

                if sent < 0 {
                    return Err(map_errno());
                }
            }
        }

        let mut recv_buf = [0u8; 2048];
        let mut src_addr: libc::sockaddr_storage = unsafe { std::mem::zeroed() };
        let mut addr_len = std::mem::size_of::<libc::sockaddr_storage>() as libc::socklen_t;

        let recvd = unsafe {
            libc::recvfrom(
                self.fd,
                recv_buf.as_mut_ptr() as *mut libc::c_void,
                recv_buf.len(),
                0,
                &mut src_addr as *mut _ as *mut libc::sockaddr,
                &mut addr_len,
            )
        };

        let rtt = start.elapsed();

        if recvd < 0 {
            return Err(map_errno());
        }

        let reply = match target {
            IpAddr::V4(_) => Icmpv4Packet::decode_reply(&recv_buf[..recvd as usize])?,
            IpAddr::V6(_) => Icmpv6Packet::decode_reply(&recv_buf[..recvd as usize])?,
        };

        if reply.id != id || reply.seq != seq {
            return Err(Error::InvalidPacket);
        }

        Ok(ProbeResult {
            seq,
            rtt_us: rtt.as_micros() as u32,
            ttl: reply.ttl,
            mode: self.mode,
        })
    }

    fn mode(&self) -> ProbeMode {
        self.mode
    }
}

fn map_errno() -> Error {
    let errno = unsafe { *libc::__error() };
    match errno {
        libc::EPERM | libc::EACCES => Error::PermissionDenied,
        libc::ENETUNREACH => Error::NetworkUnreachable,
        libc::EHOSTUNREACH => Error::HostUnreachable,
        libc::ETIMEDOUT | libc::EAGAIN => Error::Timeout,
        _ => Error::Unknown,
    }
}

fn get_local_ipv6() -> Result<[u8; 16]> {
    Ok([0xfe, 0x80, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1])
}