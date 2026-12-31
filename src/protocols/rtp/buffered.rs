//! Buffered (TCP) RTP carriage: 23-bit sequence header and length-prefixed frames.

use crate::clock::RtpTimestamp;
use crate::error::RtpError;
use crate::packet::HEADER_LEN;

pub const BUFFERED_SEQUENCE_MASK: u32 = 0x007f_ffff;
pub const FRAME_PREFIX_LEN: usize = 2;

/// One decrypted buffered packet: timing plus the still-encoded access unit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BufferedPacket {
    pub sequence: u32,
    pub rtp_time: RtpTimestamp,
    pub payload: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BufferedHeader {
    pub sequence: u32,
    pub timestamp: RtpTimestamp,
    pub ssrc: u32,
}

impl BufferedHeader {
    pub fn new(sequence: u32, timestamp: RtpTimestamp, ssrc: u32) -> Self {
        Self {
            sequence: sequence & BUFFERED_SEQUENCE_MASK,
            timestamp,
            ssrc,
        }
    }

    pub fn encode(&self) -> [u8; HEADER_LEN] {
        let mut out = [0u8; HEADER_LEN];
        let marked = 0x0080_0000 | (self.sequence & BUFFERED_SEQUENCE_MASK);
        out[0] = 0x80;
        out[1..4].copy_from_slice(&marked.to_be_bytes()[1..4]);
        out[4..8].copy_from_slice(&self.timestamp.get().to_be_bytes());
        out[8..12].copy_from_slice(&self.ssrc.to_be_bytes());
        out
    }

    pub fn parse(bytes: &[u8]) -> Result<Self, RtpError> {
        if bytes.len() < HEADER_LEN {
            return Err(RtpError::ShortBufferedHeader);
        }
        if bytes[0] >> 6 != 2 {
            return Err(RtpError::BufferedVersion);
        }
        if bytes[1] & 0x80 == 0 {
            return Err(RtpError::BufferedMarker);
        }
        let sequence =
            u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) & BUFFERED_SEQUENCE_MASK;
        Ok(Self {
            sequence,
            timestamp: RtpTimestamp::new(u32::from_be_bytes([
                bytes[4], bytes[5], bytes[6], bytes[7],
            ])),
            ssrc: u32::from_be_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]),
        })
    }
}

pub fn frame_buffered(packet: &[u8]) -> Result<Vec<u8>, RtpError> {
    let total = packet
        .len()
        .checked_add(FRAME_PREFIX_LEN)
        .and_then(|n| u16::try_from(n).ok())
        .ok_or(RtpError::BufferedLengthOverflow)?;
    let mut out = Vec::with_capacity(usize::from(total));
    out.extend_from_slice(&total.to_be_bytes());
    out.extend_from_slice(packet);
    Ok(out)
}

#[derive(Debug, Default)]
pub struct BufferedFrameDecoder {
    pending: Vec<u8>,
}

impl BufferedFrameDecoder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, bytes: &[u8]) {
        self.pending.extend_from_slice(bytes);
    }

    pub fn buffered(&self) -> usize {
        self.pending.len()
    }

    pub fn next_packet(&mut self) -> Result<Option<Vec<u8>>, RtpError> {
        if self.pending.len() < FRAME_PREFIX_LEN {
            return Ok(None);
        }
        let total = usize::from(u16::from_be_bytes([self.pending[0], self.pending[1]]));
        if total < FRAME_PREFIX_LEN {
            return Err(RtpError::BufferedFrameTooShort);
        }
        if self.pending.len() < total {
            return Ok(None);
        }
        let packet = self.pending[FRAME_PREFIX_LEN..total].to_vec();
        self.pending.drain(..total);
        Ok(Some(packet))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buffered_header_roundtrip_preserves_23_bit_sequence() {
        let header = BufferedHeader::new(0x12_3456, RtpTimestamp::new(9), 7);
        let parsed = BufferedHeader::parse(&header.encode()).unwrap();
        assert_eq!(parsed.sequence, 0x12_3456);
        assert_eq!(parsed.ssrc, 7);
        assert_eq!(parsed.timestamp.get(), 9);
    }

    #[test]
    fn buffered_parse_rejects_realtime_header_without_marker() {
        let realtime = [0x80, 0x60, 0, 9, 0, 0, 0, 10, 0, 0, 0, 7];
        assert!(BufferedHeader::parse(&realtime).is_err());
    }

    #[test]
    fn frame_then_decode_returns_packet() {
        let framed = frame_buffered(&[9, 8, 7]).unwrap();
        let mut dec = BufferedFrameDecoder::new();
        dec.push(&framed);
        assert_eq!(dec.next_packet().unwrap(), Some(vec![9, 8, 7]));
    }

    #[test]
    fn decoder_waits_for_split_frame_then_returns_packet() {
        let framed = frame_buffered(&[9, 8, 7]).unwrap();
        let mut dec = BufferedFrameDecoder::new();
        dec.push(&framed[..2]);
        assert_eq!(dec.next_packet().unwrap(), None);
        dec.push(&framed[2..]);
        assert_eq!(dec.next_packet().unwrap(), Some(vec![9, 8, 7]));
    }

    #[test]
    fn decoder_rejects_length_shorter_than_prefix() {
        let mut dec = BufferedFrameDecoder::new();
        dec.push(&[0, 1]);
        assert!(dec.next_packet().is_err());
    }
}
