use crate::{Error, Result};
use crate::checksum::{checksum_v4, checksum_v6};

pub const ICMPV4_ECHO_REQUEST: u8 = 8;
pub const ICMPV4_ECHO_REPLY: u8 = 0;
pub const ICMPV6_ECHO_REQUEST: u8 = 128;
pub const ICMPV6_ECHO_REPLY: u8 = 129;

pub const ICMP_HEADER_SIZE: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IcmpType {
    EchoRequest,
    EchoReply,
}

#[derive(Debug, Clone, Copy)]
pub struct EchoRequest {
    pub id: u16,
    pub seq: u16,
}

#[derive(Debug, Clone, Copy)]
pub struct EchoReply {
    pub id: u16,
    pub seq: u16,
    pub ttl: u8,
}

pub struct Icmpv4Packet;

impl Icmpv4Packet {
    pub fn encode_request(buf: &mut [u8], id: u16, seq: u16, payload: &[u8]) -> Result<usize> {
        let total = ICMP_HEADER_SIZE + payload.len();
        if buf.len() < total {
            return Err(Error::BufferTooSmall);
        }

        buf[0] = ICMPV4_ECHO_REQUEST;
        buf[1] = 0;
        buf[2] = 0;
        buf[3] = 0;
        buf[4..6].copy_from_slice(&id.to_be_bytes());
        buf[6..8].copy_from_slice(&seq.to_be_bytes());

        if !payload.is_empty() {
            buf[8..total].copy_from_slice(payload);
        }

        let cksum = checksum_v4(&buf[..total]);
        buf[2..4].copy_from_slice(&cksum.to_be_bytes());

        Ok(total)
    }

    pub fn decode_reply(buf: &[u8]) -> Result<EchoReply> {
        if buf.len() < ICMP_HEADER_SIZE {
            return Err(Error::BufferTooSmall);
        }

        let typ = buf[0];
        if typ != ICMPV4_ECHO_REPLY {
            return Err(Error::InvalidType);
        }

        let code = buf[1];
        if code != 0 {
            return Err(Error::InvalidCode);
        }

        let id = u16::from_be_bytes([buf[4], buf[5]]);
        let seq = u16::from_be_bytes([buf[6], buf[7]]);

        Ok(EchoReply { id, seq, ttl: 0 })
    }
}

pub struct Icmpv6Packet;

impl Icmpv6Packet {
    pub fn encode_request(
        buf: &mut [u8],
        src: &[u8; 16],
        dst: &[u8; 16],
        id: u16,
        seq: u16,
        payload: &[u8],
    ) -> Result<usize> {
        let total = ICMP_HEADER_SIZE + payload.len();
        if buf.len() < total {
            return Err(Error::BufferTooSmall);
        }

        buf[0] = ICMPV6_ECHO_REQUEST;
        buf[1] = 0;
        buf[2] = 0;
        buf[3] = 0;
        buf[4..6].copy_from_slice(&id.to_be_bytes());
        buf[6..8].copy_from_slice(&seq.to_be_bytes());

        if !payload.is_empty() {
            buf[8..total].copy_from_slice(payload);
        }

        let cksum = checksum_v6(src, dst, 58, &buf[..total]);
        buf[2..4].copy_from_slice(&cksum.to_be_bytes());

        Ok(total)
    }

    pub fn decode_reply(buf: &[u8]) -> Result<EchoReply> {
        if buf.len() < ICMP_HEADER_SIZE {
            return Err(Error::BufferTooSmall);
        }

        let typ = buf[0];
        if typ != ICMPV6_ECHO_REPLY {
            return Err(Error::InvalidType);
        }

        let code = buf[1];
        if code != 0 {
            return Err(Error::InvalidCode);
        }

        let id = u16::from_be_bytes([buf[4], buf[5]]);
        let seq = u16::from_be_bytes([buf[6], buf[7]]);

        Ok(EchoReply { id, seq, ttl: 0 })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_icmpv4_encode_decode() {
        let mut buf = [0u8; 64];
        let payload = b"test";
        let len = Icmpv4Packet::encode_request(&mut buf, 1, 2, payload).unwrap();

        assert_eq!(len, ICMP_HEADER_SIZE + payload.len());
        assert_eq!(buf[0], ICMPV4_ECHO_REQUEST);
        assert_eq!(buf[1], 0);

        let reply_buf = [ICMPV4_ECHO_REPLY, 0, 0, 0, 0, 1, 0, 2];
        let reply = Icmpv4Packet::decode_reply(&reply_buf).unwrap();
        assert_eq!(reply.id, 1);
        assert_eq!(reply.seq, 2);
    }

    #[test]
    fn test_icmpv6_encode_decode() {
        let mut buf = [0u8; 64];
        let src = [0xfe, 0x80, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1];
        let dst = [0xfe, 0x80, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2];
        let payload = b"test";
        let len = Icmpv6Packet::encode_request(&mut buf, &src, &dst, 1, 2, payload).unwrap();

        assert_eq!(len, ICMP_HEADER_SIZE + payload.len());
        assert_eq!(buf[0], ICMPV6_ECHO_REQUEST);

        let reply_buf = [ICMPV6_ECHO_REPLY, 0, 0, 0, 0, 1, 0, 2];
        let reply = Icmpv6Packet::decode_reply(&reply_buf).unwrap();
        assert_eq!(reply.id, 1);
        assert_eq!(reply.seq, 2);
    }
}