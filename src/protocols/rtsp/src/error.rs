//! RTSP session failures. Concrete reasons map onto shared [`kernel`] kinds.

use kernel::{
    transport::{TransportKitError, TransportPhase, TransportSublayer, WireFault},
    ErrorKind, Protocol, ProtocolError,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RtspError {
    Direction,
    NotSetup,
    Wire(WireFault),
}

impl RtspError {
    pub fn timeout(detail: impl Into<String>) -> Self {
        Self::Wire(WireFault::timeout(detail))
    }

    pub fn transient(detail: impl Into<String>) -> Self {
        Self::Wire(WireFault::transient(detail))
    }

    pub fn adapter(detail: impl Into<String>) -> Self {
        Self::Wire(WireFault::adapter(detail))
    }
}

impl std::fmt::Display for RtspError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Direction => write!(f, "rtsp session is push out or push in"),
            Self::NotSetup => write!(f, "session is not set up"),
            Self::Wire(w) => write!(f, "{w}"),
        }
    }
}

impl std::error::Error for RtspError {}

impl ProtocolError for RtspError {
    fn protocol(&self) -> Protocol {
        Protocol::RTSP
    }

    fn kind(&self) -> ErrorKind {
        match self {
            Self::Direction | Self::NotSetup => ErrorKind::Validation,
            Self::Wire(w) => w.error_kind(),
        }
    }
}

impl TransportKitError for RtspError {
    fn transport_sublayer(&self) -> TransportSublayer {
        match self {
            Self::Direction | Self::NotSetup => TransportSublayer::Multiplexing,
            Self::Wire(_) => TransportSublayer::Multiplexing,
        }
    }

    fn transport_phase(&self) -> TransportPhase {
        match self {
            Self::NotSetup => TransportPhase::Establishment,
            Self::Direction => TransportPhase::Establishment,
            Self::Wire(WireFault::Timeout { .. }) => TransportPhase::Establishment,
            Self::Wire(_) => TransportPhase::Transfer,
        }
    }
}