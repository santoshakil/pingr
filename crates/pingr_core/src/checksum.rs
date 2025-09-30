pub fn checksum_v4(data: &[u8]) -> u16 {
    let mut sum: u32 = 0;
    let mut idx = 0;

    while idx < data.len() - 1 {
        sum += u32::from(u16::from_be_bytes([data[idx], data[idx + 1]]));
        idx += 2;
    }

    if idx < data.len() {
        sum += u32::from(data[idx]) << 8;
    }

    while sum >> 16 != 0 {
        sum = (sum & 0xFFFF) + (sum >> 16);
    }

    !sum as u16
}

pub fn checksum_v6(src: &[u8; 16], dst: &[u8; 16], proto: u8, data: &[u8]) -> u16 {
    let mut sum: u32 = 0;

    for i in (0..16).step_by(2) {
        sum += u32::from(u16::from_be_bytes([src[i], src[i + 1]]));
    }

    for i in (0..16).step_by(2) {
        sum += u32::from(u16::from_be_bytes([dst[i], dst[i + 1]]));
    }

    let len = data.len() as u32;
    sum += len >> 16;
    sum += len & 0xFFFF;

    sum += u32::from(proto);

    let mut idx = 0;
    while idx < data.len() - 1 {
        sum += u32::from(u16::from_be_bytes([data[idx], data[idx + 1]]));
        idx += 2;
    }

    if idx < data.len() {
        sum += u32::from(data[idx]) << 8;
    }

    while sum >> 16 != 0 {
        sum = (sum & 0xFFFF) + (sum >> 16);
    }

    !sum as u16
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_checksum_v4() {
        let data = [0x08, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x01];
        let cksum = checksum_v4(&data);
        assert_ne!(cksum, 0);
    }

    #[test]
    fn test_checksum_v4_zero() {
        let data = [0x00; 8];
        let cksum = checksum_v4(&data);
        assert_eq!(cksum, 0xFFFF);
    }

    #[test]
    fn test_checksum_v6() {
        let src = [0xfe, 0x80, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1];
        let dst = [0xfe, 0x80, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2];
        let data = [0x80, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x01];
        let cksum = checksum_v6(&src, &dst, 58, &data);
        assert_ne!(cksum, 0);
    }
}