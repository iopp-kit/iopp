//! RFC 3550 header encode/decode. Datagram I/O stays in product adapters.

use crate::clock::RtpTimestamp;
use crate::control::AUDIO_PAYLOAD_TYPE;
use crate::error::RtpError;

pub const HEADER_LEN: usize = 12;
pub const VERSION_BYTE: u8 = 0x80;
pub const MARKER_BIT: u8 = 0x80;

/// Timed payload unit on the framing sublayer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RtpPacket {
    pub sequence: u16,
    pub timestamp: RtpTimestamp,
    pub payload_type: u8,
    pub ssrc: u32,
    pub marker: bool,
    pub payload: Vec<u8>,
}

/// Realtime RTP header (RFC 3550, 12 bytes).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RtpHeader {
    pub marker: bool,
    pub payload_type: u8,
    pub sequence: u16,
    pub timestamp: RtpTimestamp,
    pub ssrc: u32,
}

impl RtpHeader {
    pub fn audio(first: bool, sequence: u16, timestamp: RtpTimestamp, ssrc: u32) -> Self {
        Self {
            marker: first,
            payload_type: AUDIO_PAYLOAD_TYPE,
            sequence,
            timestamp,
            ssrc,
        }
    }

    pub fn encode(&self) -> [u8; HEADER_LEN] {
        let mut out = [0u8; HEADER_LEN];
        out[0] = VERSION_BYTE;
        out[1] = (self.payload_type & 0x7f) | if self.marker { MARKER_BIT } else { 0 };
        out[2..4].copy_from_slice(&self.sequence.to_be_bytes());
        out[4..8].copy_from_slice(&self.timestamp.get().to_be_bytes());
        out[8..12].copy_from_slice(&self.ssrc.to_be_bytes());
        out
    }

    pub fn parse(bytes: &[u8]) -> Result<Self, RtpError> {
        if bytes.len() < HEADER_LEN {
            return Err(RtpError::ShortHeader);
        }
        if bytes[0] >> 6 != 2 {
            return Err(RtpError::Version);
        }
        Ok(Self {
            marker: bytes[1] & MARKER_BIT != 0,
            payload_type: bytes[1] & 0x7f,
            sequence: u16::from_be_bytes([bytes[2], bytes[3]]),
            timestamp: RtpTimestamp::new(u32::from_be_bytes([
                bytes[4], bytes[5], bytes[6], bytes[7],
            ])),
            ssrc: u32::from_be_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]),
        })
    }
}

impl RtpPacket {
    pub fn header(&self) -> RtpHeader {
        RtpHeader {
            marker: self.marker,
            payload_type: self.payload_type,
            sequence: self.sequence,
            timestamp: self.timestamp,
            ssrc: self.ssrc,
        }
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(HEADER_LEN + self.payload.len());
        out.extend_from_slice(&self.header().encode());
        out.extend_from_slice(&self.payload);
        out
    }

    /// Decode a datagram. CSRC list, header extension, and padding are stripped
    /// from `payload`.
    pub fn decode(bytes: &[u8]) -> Result<Self, RtpError> {
        if bytes.len() < HEADER_LEN {
            return Err(RtpError::ShortPacket);
        }
        if bytes[0] >> 6 != 2 {
            return Err(RtpError::Version);
        }
        let padding = bytes[0] & 0x20 != 0;
        let extension = bytes[0] & 0x10 != 0;
        let csrc_count = (bytes[0] & 0x0f) as usize;
        let marker = bytes[1] & 0x80 != 0;
        let payload_type = bytes[1] & 0x7f;
        let sequence = u16::from_be_bytes([bytes[2], bytes[3]]);
        let timestamp =
            RtpTimestamp::new(u32::from_be_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]));
        let ssrc = u32::from_be_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]);

        let mut offset = HEADER_LEN + csrc_count * 4;
        if bytes.len() < offset {
            return Err(RtpError::ShortCsrc);
        }
        if extension {
            if bytes.len() < offset + 4 {
                return Err(RtpError::ShortExtensionHeader);
            }
            let ext_words = u16::from_be_bytes([bytes[offset + 2], bytes[offset + 3]]) as usize;
            offset += 4 + ext_words * 4;
            if bytes.len() < offset {
                return Err(RtpError::ShortExtensionBody);
            }
        }

        let mut end = bytes.len();
        if padding {
            let pad = *bytes.last().ok_or(RtpError::ShortPadding)? as usize;
            if pad == 0 || pad > end.saturating_sub(offset) {
                return Err(RtpError::InvalidPadding);
            }
            end -= pad;
        }
        if end < offset {
            return Err(RtpError::PayloadUnderflow);
        }

        Ok(Self {
            sequence,
            timestamp,
            payload_type,
            ssrc,
            marker,
            payload: bytes[offset..end].to_vec(),
        })
    }
}

pub trait SendPacket {
    fn send(&mut self, packet: &RtpPacket) -> Result<(), RtpError>;
}

pub trait RecvPacket {
    fn recv(&mut self) -> Result<RtpPacket, RtpError>;

    fn set_recv_deadline(&mut self, deadline: crate::RecvDeadline) -> Result<(), RtpError> {
        let _ = deadline;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> RtpPacket {
        RtpPacket {
            sequence: 9,
            timestamp: RtpTimestamp::new(10),
            payload_type: 96,
            ssrc: 0x1122_3344,
            marker: true,
            payload: vec![4, 5],
        }
    }

    #[test]
    fn packet_holds_sequence_and_payload() {
        let packet = RtpPacket {
            sequence: 1,
            timestamp: RtpTimestamp::new(352),
            payload_type: 96,
            ssrc: 0,
            marker: false,
            payload: vec![1, 2, 3],
        };
        assert_eq!(packet.sequence, 1);
        assert_eq!(packet.payload.len(), 3);
    }

    #[test]
    fn audio_header_roundtrip_preserves_ssrc_and_marker() {
        let header = RtpHeader::audio(true, 9, RtpTimestamp::new(10), 0x1122_3344);
        let parsed = RtpHeader::parse(&header.encode()).unwrap();
        assert_eq!(parsed, header);
        assert_eq!(parsed.payload_type, AUDIO_PAYLOAD_TYPE);
    }

    #[test]
    fn encode_then_decode_roundtrip_preserves_header() {
        let packet = sample();
        let bytes = packet.encode();
        let got = RtpPacket::decode(&bytes).unwrap();
        assert_eq!(got, packet);
    }

    #[test]
    fn decode_short_packet_returns_error() {
        assert!(RtpPacket::decode(&[0x80, 0x60]).is_err());
    }

    #[test]
    fn decode_wrong_version_returns_error() {
        let mut bytes = sample().encode();
        bytes[0] = 0x40;
        assert!(RtpPacket::decode(&bytes).is_err());
    }

    #[test]
    fn decode_csrc_list_strips_contributors_from_payload() {
        let mut bytes = sample().encode();
        bytes[0] |= 0x01; // CC = 1
        bytes.splice(HEADER_LEN..HEADER_LEN, [0, 0, 0, 7]);
        let got = RtpPacket::decode(&bytes).unwrap();
        assert_eq!(got.payload, vec![4, 5]);
    }

    #[test]
    fn decode_padding_trims_payload() {
        let mut bytes = sample().encode();
        bytes[0] |= 0x20;
        bytes.extend_from_slice(&[0, 0, 3]);
        let got = RtpPacket::decode(&bytes).unwrap();
        assert_eq!(got.payload, vec![4, 5]);
    }

    #[test]
    fn decode_extension_skips_header_body() {
        let mut bytes = sample().encode();
        bytes[0] |= 0x10;
        bytes.splice(HEADER_LEN..HEADER_LEN, [0xbe, 0xde, 0x00, 0x01, 0, 0, 0, 0]);
        let got = RtpPacket::decode(&bytes).unwrap();
        assert_eq!(got.payload, vec![4, 5]);
    }

    struct Loopback {
        queued: Option<RtpPacket>,
    }

    impl SendPacket for Loopback {
        fn send(&mut self, packet: &RtpPacket) -> Result<(), RtpError> {
            self.queued = Some(packet.clone());
            Ok(())
        }
    }

    impl RecvPacket for Loopback {
        fn recv(&mut self) -> Result<RtpPacket, RtpError> {
            self.queued
                .take()
                .ok_or_else(|| RtpError::transient("empty"))
        }
    }

    #[test]
    fn send_then_recv_fake_preserves_sequence() {
        let mut port = Loopback { queued: None };
        port.send(&sample()).unwrap();
        assert_eq!(port.recv().unwrap().sequence, 9);
    }
}
