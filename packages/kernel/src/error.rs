//! Cross-layer classified failures: shared kinds, recovery actions, and [`ProtocolError`].
//!
//! Layer-specific blueprint [`Failure`] types belong under `service/`, `integration/`, and `transport/`.
//!
//! Kits own concrete error types. Those types map onto [`ErrorKind`] and project
//! a [`ClassifiedError`] for logs, tray, and shared recovery.

use std::time::Duration;

use crate::transport::protocol::Protocol;

/// Shared failure kinds. Every carrier kit maps its own codes onto this set.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorKind {
    Transient,
    RateLimited,
    Authentication,
    Validation,
    NotFound,
    Permanent,
    RefusedBeforeSend,
    /// Peer is occupied with another exchange. Retry soon.
    Busy,
    /// Peer is not offering this operation right now.
    Unavailable,
    /// A slot or budget is exhausted. Free a resource, then retry.
    Capacity,
    /// Too many failures. Wait out a lockout or reset the peer.
    Locked,
    /// No stored trust yet. Pair or authenticate first.
    Unpaired,
    /// Bytes parsed, but the MAC, tag, or decrypt check failed.
    Integrity,
    /// A deadline elapsed.
    Timeout,
}

/// What a product should do after a classified failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Recovery {
    Retry,
    Wait,
    Authenticate,
    Pair,
    Rekey,
    Reset,
    FreeCapacity,
    FixInput,
    Stop,
}

impl Recovery {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Retry => "retry",
            Self::Wait => "wait",
            Self::Authenticate => "authenticate",
            Self::Pair => "pair",
            Self::Rekey => "rekey",
            Self::Reset => "reset",
            Self::FreeCapacity => "free_capacity",
            Self::FixInput => "fix_input",
            Self::Stop => "stop",
        }
    }

    /// Next recovery action after this one succeeds. `None` means the original
    /// operation is retried by the recovery protocol, or recovery has stopped.
    pub fn follow_up(self) -> Option<Self> {
        match self {
            Self::Retry | Self::Stop => None,
            Self::Wait
            | Self::Authenticate
            | Self::Pair
            | Self::Rekey
            | Self::Reset
            | Self::FreeCapacity
            | Self::FixInput => Some(Self::Retry),
        }
    }
}

impl ErrorKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Transient => "transient",
            Self::RateLimited => "rate_limited",
            Self::Authentication => "authentication",
            Self::Validation => "validation",
            Self::NotFound => "not_found",
            Self::Permanent => "permanent",
            Self::RefusedBeforeSend => "refused_before_send",
            Self::Busy => "busy",
            Self::Unavailable => "unavailable",
            Self::Capacity => "capacity",
            Self::Locked => "locked",
            Self::Unpaired => "unpaired",
            Self::Integrity => "integrity",
            Self::Timeout => "timeout",
        }
    }

    /// Whether a later retry can succeed without a new pairing, reset, or input fix.
    pub fn retryable(self) -> bool {
        matches!(
            self,
            Self::Transient | Self::RateLimited | Self::Busy | Self::Unavailable | Self::Timeout
        )
    }

    pub fn recovery(self) -> Recovery {
        match self {
            Self::Transient | Self::Timeout => Recovery::Retry,
            Self::RateLimited | Self::Busy | Self::Unavailable => Recovery::Wait,
            Self::Authentication => Recovery::Authenticate,
            Self::Unpaired => Recovery::Pair,
            Self::Integrity => Recovery::Rekey,
            Self::Locked => Recovery::Reset,
            Self::Capacity => Recovery::FreeCapacity,
            Self::Validation => Recovery::FixInput,
            Self::NotFound | Self::Permanent | Self::RefusedBeforeSend => Recovery::Stop,
        }
    }
}

/// A classified failure stamped with the protocol that produced it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClassifiedError {
    pub protocol: Protocol,
    pub kind: ErrorKind,
    pub message: String,
    pub retry_after: Option<Duration>,
}

impl ClassifiedError {
    pub fn new(protocol: Protocol, kind: ErrorKind, message: impl Into<String>) -> Self {
        Self {
            protocol,
            kind,
            message: message.into(),
            retry_after: None,
        }
    }

    pub fn with_retry_after(mut self, delay: Duration) -> Self {
        self.retry_after = Some(delay);
        self
    }

    pub fn retryable(&self) -> bool {
        self.kind.retryable()
    }

    pub fn recovery(&self) -> Recovery {
        self.kind.recovery()
    }
}

impl std::fmt::Display for ClassifiedError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} {} {}: {}",
            self.protocol.name,
            self.protocol.layer.as_str(),
            self.kind.as_str(),
            self.message
        )
    }
}

impl std::error::Error for ClassifiedError {}

/// A protocol-owned failure that maps onto the shared kind and recovery table.
pub trait ProtocolError: std::fmt::Display {
    fn protocol(&self) -> Protocol;
    fn kind(&self) -> ErrorKind;

    fn retry_after(&self) -> Option<Duration> {
        None
    }

    fn classified(&self) -> ClassifiedError {
        let mut error = ClassifiedError::new(self.protocol(), self.kind(), self.to_string());
        if let Some(delay) = self.retry_after() {
            error = error.with_retry_after(delay);
        }
        error
    }

    fn recovery(&self) -> Recovery {
        self.kind().recovery()
    }

    fn retryable(&self) -> bool {
        self.kind().retryable()
    }
}

impl ProtocolError for ClassifiedError {
    fn protocol(&self) -> Protocol {
        self.protocol
    }

    fn kind(&self) -> ErrorKind {
        self.kind
    }

    fn retry_after(&self) -> Option<Duration> {
        self.retry_after
    }

    fn classified(&self) -> ClassifiedError {
        self.clone()
    }
}

impl From<&dyn ProtocolError> for ClassifiedError {
    fn from(error: &dyn ProtocolError) -> Self {
        error.classified()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transport::protocol::{Layer, Protocol};

    #[test]
    fn distinguished_kinds_have_stable_names() {
        assert_eq!(ErrorKind::Busy.as_str(), "busy");
        assert_eq!(ErrorKind::Unpaired.as_str(), "unpaired");
        assert_eq!(ErrorKind::Integrity.as_str(), "integrity");
        assert_eq!(ErrorKind::Locked.as_str(), "locked");
        assert_eq!(ErrorKind::Capacity.as_str(), "capacity");
        assert_eq!(ErrorKind::Timeout.as_str(), "timeout");
        assert_eq!(ErrorKind::Unavailable.as_str(), "unavailable");
    }

    #[test]
    fn recovery_follows_kind_across_protocols() {
        assert_eq!(ErrorKind::Unpaired.recovery(), Recovery::Pair);
        assert_eq!(ErrorKind::Integrity.recovery(), Recovery::Rekey);
        assert_eq!(ErrorKind::Locked.recovery(), Recovery::Reset);
        assert_eq!(ErrorKind::Busy.recovery(), Recovery::Wait);
        assert_eq!(ErrorKind::Timeout.recovery(), Recovery::Retry);
        assert_eq!(ErrorKind::Authentication.recovery(), Recovery::Authenticate);
    }

    #[test]
    fn classified_error_keeps_protocol_identity() {
        let hap = ClassifiedError::new(Protocol::HAP, ErrorKind::Unpaired, "verify refused");
        let rtp = ClassifiedError::new(Protocol::RTP, ErrorKind::Integrity, "open failed");
        let http = ClassifiedError::new(Protocol::HTTP, ErrorKind::Authentication, "401");
        assert_eq!(hap.protocol.layer, Layer::Trust);
        assert_eq!(rtp.protocol.layer, Layer::Carriage);
        assert_eq!(http.protocol.name, "http");
        assert_eq!(hap.recovery(), Recovery::Pair);
        assert_eq!(rtp.recovery(), Recovery::Rekey);
        assert!(hap.to_string().contains("hap trust unpaired"));
    }

    #[test]
    fn retryable_covers_wait_and_timeout_only() {
        assert!(ErrorKind::Busy.retryable());
        assert!(ErrorKind::Timeout.retryable());
        assert!(!ErrorKind::Authentication.retryable());
        assert!(!ErrorKind::Unpaired.retryable());
        assert!(!ErrorKind::Locked.retryable());
        assert!(!ErrorKind::Integrity.retryable());
        assert!(!ErrorKind::Capacity.retryable());
    }

    #[test]
    fn classified_error_is_a_protocol_error() {
        let error = ClassifiedError::new(Protocol::HAP, ErrorKind::Unpaired, "verify refused")
            .with_retry_after(Duration::from_secs(2));
        assert_eq!(ProtocolError::kind(&error), ErrorKind::Unpaired);
        assert_eq!(error.classified().retry_after, Some(Duration::from_secs(2)));
        assert_eq!(
            ClassifiedError::from(&error as &dyn ProtocolError).kind,
            ErrorKind::Unpaired
        );
    }
}