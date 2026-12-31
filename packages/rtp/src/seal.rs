//! Packet seal/open ports. Cipher implementations stay in adapters.

use crate::error::RtpError;
use crate::packet::HEADER_LEN;

pub const TAG_LEN: usize = 16;
pub const NONCE_LEN: usize = 8;
pub const TRAILER_LEN: usize = TAG_LEN + NONCE_LEN;

/// Associated data for a sealed audio packet: timestamp + SSRC.
pub fn associated_data(header: &[u8; HEADER_LEN]) -> [u8; 8] {
    let mut aad = [0u8; 8];
    aad.copy_from_slice(&header[4..12]);
    aad
}

/// Wire layout of a sealed realtime packet: header, ciphertext, tag, nonce trailer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SealedLayout<'a> {
    pub header: [u8; HEADER_LEN],
    pub ciphertext: &'a [u8],
    pub tag: &'a [u8],
    pub nonce: u64,
}

/// Splits a sealed packet without decrypting. Cipher open stays in adapters.
pub fn split_sealed(packet: &[u8]) -> Result<SealedLayout<'_>, RtpError> {
    if packet.len() < HEADER_LEN + TRAILER_LEN {
        return Err(RtpError::ShortSealed);
    }
    let mut header = [0u8; HEADER_LEN];
    header.copy_from_slice(&packet[..HEADER_LEN]);
    let nonce_at = packet.len() - NONCE_LEN;
    let tag_at = nonce_at - TAG_LEN;
    let mut counter = [0u8; NONCE_LEN];
    counter.copy_from_slice(&packet[nonce_at..]);
    Ok(SealedLayout {
        header,
        ciphertext: &packet[HEADER_LEN..tag_at],
        tag: &packet[tag_at..nonce_at],
        nonce: u64::from_le_bytes(counter),
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenedPacket {
    pub header: [u8; HEADER_LEN],
    pub payload: Vec<u8>,
    pub nonce: u64,
}

pub trait SealPacket {
    fn next_nonce(&self) -> u64;
    fn seal(&mut self, header: &[u8; HEADER_LEN], payload: &[u8]) -> Result<Vec<u8>, RtpError>;
}

pub trait OpenPacket {
    fn open(&mut self, packet: &[u8]) -> Result<OpenedPacket, RtpError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn associated_data_is_timestamp_and_ssrc() {
        let mut header = [0u8; HEADER_LEN];
        header[4..12].copy_from_slice(&[1, 2, 3, 4, 5, 6, 7, 8]);
        assert_eq!(associated_data(&header), [1, 2, 3, 4, 5, 6, 7, 8]);
    }

    #[test]
    fn split_sealed_reads_tag_and_le_nonce() {
        let mut packet = vec![0u8; HEADER_LEN];
        packet.extend_from_slice(&[9, 9]);
        packet.extend_from_slice(&[1u8; TAG_LEN]);
        packet.extend_from_slice(&7u64.to_le_bytes());
        let layout = split_sealed(&packet).unwrap();
        assert_eq!(layout.ciphertext, &[9, 9]);
        assert_eq!(layout.tag.len(), TAG_LEN);
        assert_eq!(layout.nonce, 7);
    }
}
