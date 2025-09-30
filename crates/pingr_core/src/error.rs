#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Error {
    InvalidPacket = 1,
    BufferTooSmall = 2,
    InvalidChecksum = 3,
    InvalidType = 4,
    InvalidCode = 5,
    Timeout = 6,
    PermissionDenied = 7,
    NetworkUnreachable = 8,
    HostUnreachable = 9,
    Unknown = 255,
}

pub type Result<T> = core::result::Result<T, Error>;

impl Error {
    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn from_u8(val: u8) -> Self {
        match val {
            1 => Error::InvalidPacket,
            2 => Error::BufferTooSmall,
            3 => Error::InvalidChecksum,
            4 => Error::InvalidType,
            5 => Error::InvalidCode,
            6 => Error::Timeout,
            7 => Error::PermissionDenied,
            8 => Error::NetworkUnreachable,
            9 => Error::HostUnreachable,
            _ => Error::Unknown,
        }
    }
}