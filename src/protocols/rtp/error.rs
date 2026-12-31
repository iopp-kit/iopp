//! RTP failure types. Concrete framing outcomes map onto shared [`kernel`] kinds.

use kernel::{
    transport::{TransportKitError, TransportPhase, TransportSublayer, WireFault},
    ClassifiedError, ErrorKind, Protocol, ProtocolError,
};

use crate::packet::RtpPacket;

pub use kernel::transport::Budget;

/// Default realtime receive window.
pub type RecvDeadline = Budget;

/// RTP-owned failure. Parse reasons, decrypt, and wire outcomes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RtpError {
    ShortHeader,
    ShortPacket,
    Version,
    ShortCsrc,
    ShortExtensionHeader,
    ShortExtensionBody,
    ShortPadding,
    InvalidPadding,
    PayloadUnderflow,
    ShortSync,
    SyncVersion,
    NotSync,
    ShortRetransmitRequest,
    RetransmitRequestVersion,
    NotRetransmitRequest,
    ShortRetransmitReply,
    RetransmitReplyVersion,
    NotRetransmitReply,
    ShortBufferedHeader,
    BufferedVersion,
    BufferedMarker,
    BufferedFrameTooShort,
    BufferedLengthOverflow,
    ShortSealed,
    Integrity { detail: String },
    Wire(WireFault),
}

impl RtpError {
    pub fn integrity(detail: impl Into<String>) -> Self {
        Self::Integrity {
            detail: detail.into(),
        }
    }

    pub fn timeout(detail: impl Into<String>) -> Self {
        Self::Wire(WireFault::timeout(detail))
    }

    pub fn transient(detail: impl Into<String>) -> Self {
        Self::Wire(WireFault::transient(detail))
    }
}

impl std::fmt::Display for RtpError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ShortHeader => write!(f, "short rtp header"),
            Self::ShortPacket => write!(f, "short rtp packet"),
            Self::Version => write!(f, "rtp version must be 2"),
            Self::ShortCsrc => write!(f, "short rtp csrc list"),
            Self::ShortExtensionHeader => write!(f, "short rtp extension header"),
            Self::ShortExtensionBody => write!(f, "short rtp extension body"),
            Self::ShortPadding => write!(f, "short rtp padding"),
            Self::InvalidPadding => write!(f, "invalid rtp padding length"),
            Self::PayloadUnderflow => write!(f, "rtp payload underflow"),
            Self::ShortSync => write!(f, "short sync packet"),
            Self::SyncVersion => write!(f, "sync packet wrong version"),
            Self::NotSync => write!(f, "not a sync packet"),
            Self::ShortRetransmitRequest => write!(f, "short retransmit request"),
            Self::RetransmitRequestVersion => write!(f, "retransmit request wrong version"),
            Self::NotRetransmitRequest => write!(f, "not a retransmit request"),
            Self::ShortRetransmitReply => write!(f, "short retransmit reply"),
            Self::RetransmitReplyVersion => write!(f, "retransmit reply wrong version"),
            Self::NotRetransmitReply => write!(f, "not a retransmit reply"),
            Self::ShortBufferedHeader => write!(f, "short buffered frame header"),
            Self::BufferedVersion => write!(f, "buffered header version must be zero"),
            Self::BufferedMarker => write!(f, "buffered header must set the marker bit"),
            Self::BufferedFrameTooShort => write!(f, "buffered frame length shorter than prefix"),
            Self::BufferedLengthOverflow => write!(f, "buffered packet does not fit u16 length"),
            Self::ShortSealed => write!(f, "short sealed packet"),
            Self::Integrity { detail } => write!(f, "{detail}"),
            Self::Wire(w) => write!(f, "{w}"),
        }
    }
}

impl std::error::Error for RtpError {}

impl ProtocolError for RtpError {
    fn protocol(&self) -> Protocol {
        Protocol::RTP
    }

    fn kind(&self) -> ErrorKind {
        match self {
            Self::Integrity { .. } => ErrorKind::Integrity,
            Self::Wire(w) => w.error_kind(),
            _ => ErrorKind::Validation,
        }
    }
}

impl TransportKitError for RtpError {
    fn transport_sublayer(&self) -> TransportSublayer {
        TransportSublayer::Framing
    }

    fn transport_phase(&self) -> TransportPhase {
        match self {
            Self::Wire(WireFault::Timeout { .. }) => TransportPhase::Transfer,
            Self::Wire(_) => TransportPhase::Transfer,
            _ => TransportPhase::Transfer,
        }
    }
}

/// Header, padding, or frame bytes that do not parse.
pub fn classify_parse(message: impl Into<String>) -> ClassifiedError {
    ClassifiedError::new(Protocol::RTP, ErrorKind::Validation, message)
}

/// Packet or frame opened, but the MAC or decrypt check failed.
pub fn classify_integrity(message: impl Into<String>) -> ClassifiedError {
    RtpError::integrity(message).classified()
}

/// Receive or send deadline elapsed.
pub fn classify_timeout(message: impl Into<String>) -> ClassifiedError {
    RtpError::timeout(message).classified()
}

/// Socket or path failed in a way a later retry may clear.
pub fn classify_transient(message: impl Into<String>) -> ClassifiedError {
    RtpError::transient(message).classified()
}

impl RtpPacket {
    /// Decode a datagram and return the concrete RTP parse error.
    pub fn decode_classified(bytes: &[u8]) -> Result<Self, RtpError> {
        Self::decode(bytes)
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use kernel::{FailureKind, FailureProjection, Phase, Recovery, Sublayer};

    #[test]
    fn short_packet_classifies_as_validation() {
        let err = RtpPacket::decode_classified(&[0x80, 0x60]).unwrap_err();
        assert_eq!(err, RtpError::ShortPacket);
        assert_eq!(err.kind(), ErrorKind::Validation);
        assert_eq!(err.protocol(), Protocol::RTP);
        assert!(!err.retryable());
    }

    #[test]
    fn decrypt_failure_classifies_as_integrity() {
        let err = RtpError::integrity("packet open failed");
        assert_eq!(err.kind(), ErrorKind::Integrity);
        assert_eq!(err.recovery(), Recovery::Rekey);
        assert_eq!(err.protocol(), Protocol::RTP);
    }

    #[test]
    fn deadline_classifies_as_timeout() {
        let err = RtpError::timeout("recv timed out");
        assert_eq!(err.kind(), ErrorKind::Timeout);
        assert!(err.retryable());
    }

    #[test]
    fn default_recv_deadline_is_200ms() {
        assert_eq!(
            Budget::rtp_recv().deadline.budget,
            Duration::from_millis(200)
        );
    }

    #[test]
    fn parse_failure_projects_framing_transfer() {
        let err = RtpError::ShortPacket;
        let failure = err.failure(Phase::Transfer);
        assert_eq!(failure.sublayer, Sublayer::Framing);
        assert_eq!(failure.phase, Phase::Transfer);
        assert_eq!(failure.kind, FailureKind::BadData);
        assert_eq!(failure.retry, Recovery::FixInput);
        assert_eq!(failure.outcome_known, Some(false));
    }

    #[test]
    fn transfer_timeout_projects_unknown_outcome() {
        let err = RtpError::timeout("recv timed out");
        let failure = err.failure(Phase::Transfer);
        assert_eq!(failure.sublayer, Sublayer::Framing);
        assert_eq!(failure.phase, Phase::Transfer);
        assert_eq!(failure.kind, FailureKind::Timeout);
        assert_eq!(failure.retry, Recovery::Retry);
        assert_eq!(failure.outcome_known, Some(false));
    }

    #[test]
    fn integrity_failure_projects_rekey() {
        let err = RtpError::integrity("packet open failed");
        let failure = err.failure(Phase::Transfer);
        assert_eq!(failure.sublayer, Sublayer::Framing);
        assert_eq!(failure.kind, FailureKind::Permanent);
        assert_eq!(failure.retry, Recovery::Rekey);
    }
}