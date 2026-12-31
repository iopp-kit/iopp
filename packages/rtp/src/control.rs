//! Realtime control-port framing: sync, retransmit request, retransmit reply.

use crate::clock::RtpTimestamp;
use crate::error::RtpError;
use crate::packet::{MARKER_BIT, VERSION_BYTE};

pub const SYNC_PAYLOAD_TYPE: u8 = 0x54;
pub const RETRANSMIT_REQUEST_PAYLOAD_TYPE: u8 = 0x55;
pub const RETRANSMIT_REPLY_PAYLOAD_TYPE: u8 = 0x56;
pub const AUDIO_PAYLOAD_TYPE: u8 = 0x60;

pub const SYNC_PACKET_LEN: usize = 20;
pub const SYNC_FLAGS: u16 = 7;
pub const RETRANSMIT_REQUEST_LEN: usize = 8;
pub const MAX_RETRANSMIT_PACKETS: u16 = 1024;

/// Realtime sync packet on the control port.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SyncPacket {
    pub first: bool,
    pub flags: u16,
    pub now_without_latency: RtpTimestamp,
    /// NTP 32.32 bits (timing kit owns NTP arithmetic).
    pub ntp_bits: u64,
    pub now: RtpTimestamp,
}

impl SyncPacket {
    pub fn new(
        first: bool,
        now_without_latency: RtpTimestamp,
        ntp_bits: u64,
        now: RtpTimestamp,
    ) -> Self {
        Self {
            first,
            flags: SYNC_FLAGS,
            now_without_latency,
            ntp_bits,
            now,
        }
    }

    pub fn encode(&self) -> [u8; SYNC_PACKET_LEN] {
        let mut out = [0u8; SYNC_PACKET_LEN];
        out[0] = if self.first { 0x90 } else { 0x80 };
        out[1] = MARKER_BIT | SYNC_PAYLOAD_TYPE;
        out[2..4].copy_from_slice(&self.flags.to_be_bytes());
        out[4..8].copy_from_slice(&self.now_without_latency.get().to_be_bytes());
        out[8..16].copy_from_slice(&self.ntp_bits.to_be_bytes());
        out[16..20].copy_from_slice(&self.now.get().to_be_bytes());
        out
    }

    pub fn parse(bytes: &[u8]) -> Result<Self, RtpError> {
        if bytes.len() < SYNC_PACKET_LEN {
            return Err(RtpError::ShortSync);
        }
        if bytes[0] & 0xc0 != VERSION_BYTE {
            return Err(RtpError::SyncVersion);
        }
        if bytes[1] & 0x7f != SYNC_PAYLOAD_TYPE {
            return Err(RtpError::NotSync);
        }
        Ok(Self {
            first: bytes[0] & 0x10 != 0,
            flags: u16::from_be_bytes([bytes[2], bytes[3]]),
            now_without_latency: RtpTimestamp::new(u32::from_be_bytes([
                bytes[4], bytes[5], bytes[6], bytes[7],
            ])),
            ntp_bits: u64::from_be_bytes([
                bytes[8], bytes[9], bytes[10], bytes[11], bytes[12], bytes[13], bytes[14],
                bytes[15],
            ]),
            now: RtpTimestamp::new(u32::from_be_bytes([
                bytes[16], bytes[17], bytes[18], bytes[19],
            ])),
        })
    }
}

/// Receiver request for missing realtime packets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetransmitRequest {
    pub sequence: u16,
    pub first_lost: u16,
    pub count: u16,
}

impl RetransmitRequest {
    pub fn new(sequence: u16, first_lost: u16, count: u16) -> Self {
        Self {
            sequence,
            first_lost,
            count,
        }
    }

    pub fn parse(bytes: &[u8]) -> Result<Self, RtpError> {
        let Some(head) = bytes.get(..RETRANSMIT_REQUEST_LEN) else {
            return Err(RtpError::ShortRetransmitRequest);
        };
        if head[0] & 0xc0 != VERSION_BYTE {
            return Err(RtpError::RetransmitRequestVersion);
        }
        if head[1] & 0x7f != RETRANSMIT_REQUEST_PAYLOAD_TYPE {
            return Err(RtpError::NotRetransmitRequest);
        }
        let be = |at: usize| u16::from_be_bytes([head[at], head[at + 1]]);
        Ok(Self {
            sequence: be(2),
            first_lost: be(4),
            count: be(6),
        })
    }

    pub fn encode(&self) -> [u8; RETRANSMIT_REQUEST_LEN] {
        let mut out = [0u8; RETRANSMIT_REQUEST_LEN];
        out[0] = VERSION_BYTE;
        out[1] = MARKER_BIT | RETRANSMIT_REQUEST_PAYLOAD_TYPE;
        out[2..4].copy_from_slice(&self.sequence.to_be_bytes());
        out[4..6].copy_from_slice(&self.first_lost.to_be_bytes());
        out[6..8].copy_from_slice(&self.count.to_be_bytes());
        out
    }

    pub fn lost_sequences(&self) -> impl Iterator<Item = u16> {
        let first = self.first_lost;
        (0..self.count.min(MAX_RETRANSMIT_PACKETS)).map(move |i| first.wrapping_add(i))
    }
}

pub fn retransmit_reply(sequence: u16, original: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    write_retransmit_reply(&mut out, sequence, original);
    out
}

pub fn write_retransmit_reply(out: &mut Vec<u8>, sequence: u16, original: &[u8]) {
    out.clear();
    out.push(VERSION_BYTE);
    out.push(MARKER_BIT | RETRANSMIT_REPLY_PAYLOAD_TYPE);
    out.extend_from_slice(&sequence.to_be_bytes());
    out.extend_from_slice(original);
}

/// Payload classification of a control-port datagram (source-host checks stay in adapters).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ControlPayload {
    Retransmit(RetransmitRequest),
    Sync(SyncPacket),
    Other,
}

pub fn classify_control_payload(datagram: &[u8]) -> ControlPayload {
    if let Ok(request) = RetransmitRequest::parse(datagram) {
        return ControlPayload::Retransmit(request);
    }
    if let Ok(sync) = SyncPacket::parse(datagram) {
        return ControlPayload::Sync(sync);
    }
    ControlPayload::Other
}

/// Classification of a control-port datagram after the adapter applies the peer guard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlInput {
    Foreign,
    Retransmit { requested: u16 },
    Sync,
    Other,
}

impl ControlInput {
    pub fn from_payload(payload: &ControlPayload) -> Self {
        match payload {
            ControlPayload::Retransmit(request) => Self::Retransmit {
                requested: request.count.min(MAX_RETRANSMIT_PACKETS),
            },
            ControlPayload::Sync(_) => Self::Sync,
            ControlPayload::Other => Self::Other,
        }
    }
}

/// Sequence plus original packet carried by a retransmit reply.
pub fn parse_retransmit_reply(bytes: &[u8]) -> Result<(u16, &[u8]), RtpError> {
    if bytes.len() < 4 {
        return Err(RtpError::ShortRetransmitReply);
    }
    if bytes[0] & 0xc0 != VERSION_BYTE {
        return Err(RtpError::RetransmitReplyVersion);
    }
    if bytes[1] & 0x7f != RETRANSMIT_REPLY_PAYLOAD_TYPE {
        return Err(RtpError::NotRetransmitReply);
    }
    Ok((u16::from_be_bytes([bytes[2], bytes[3]]), &bytes[4..]))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransmitKind {
    Sync,
    Retransmit,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retransmit_request_roundtrip_preserves_fields() {
        let raw = [0x80, 0xd5, 0x00, 0x01, 0x12, 0x34, 0x00, 0x01];
        let request = RetransmitRequest::parse(&raw).unwrap();
        assert_eq!(request, RetransmitRequest::new(1, 0x1234, 1));
        assert_eq!(request.encode(), raw);
        assert_eq!(request.lost_sequences().collect::<Vec<_>>(), [0x1234]);
        let unmarked = [0x80, 0x55, 0, 0, 0xFF, 0xFF, 0, 2];
        let wrapping = RetransmitRequest::parse(&unmarked).unwrap();
        assert_eq!(wrapping.lost_sequences().collect::<Vec<_>>(), [0xFFFF, 0]);
        assert_eq!(
            RetransmitRequest::new(0, 0, u16::MAX)
                .lost_sequences()
                .count(),
            usize::from(MAX_RETRANSMIT_PACKETS)
        );
    }

    #[test]
    fn sync_packet_roundtrip_preserves_times() {
        let packet = SyncPacket::new(
            true,
            RtpTimestamp::new(100),
            0x1122_3344_5566_7788,
            RtpTimestamp::new(200),
        );
        let parsed = SyncPacket::parse(&packet.encode()).unwrap();
        assert_eq!(parsed, packet);
    }

    #[test]
    fn retransmit_reply_prefixes_original_packet() {
        let reply = retransmit_reply(7, &[1, 2, 3]);
        assert_eq!(&reply[..4], &[0x80, 0xd6, 0x00, 0x07]);
        assert_eq!(&reply[4..], &[1, 2, 3]);
        let (sequence, original) = parse_retransmit_reply(&reply).unwrap();
        assert_eq!(sequence, 7);
        assert_eq!(original, &[1, 2, 3]);
    }

    #[test]
    fn classify_control_payload_detects_retransmit_request() {
        let raw = [0x80, 0xd5, 0x00, 0x01, 0x12, 0x34, 0x00, 0x01];
        match classify_control_payload(&raw) {
            ControlPayload::Retransmit(request) => {
                assert_eq!(
                    ControlInput::from_payload(&ControlPayload::Retransmit(request)),
                    ControlInput::Retransmit { requested: 1 }
                );
            }
            other => panic!("expected retransmit, got {other:?}"),
        }
    }
}
