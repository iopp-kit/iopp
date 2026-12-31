//! Blueprint failures: sublayer, phase, kind, retry, outcome uncertainty.

use crate::error::{ClassifiedError, ErrorKind, ProtocolError, Recovery};
use crate::service::interaction::phase::Phase as InteractionPhase;
use crate::transport::phase::TransportPhase;
use crate::transport::protocol::{Layer, Protocol};

impl From<TransportPhase> for InteractionPhase {
    fn from(phase: TransportPhase) -> Self {
        match phase {
            TransportPhase::Discovery => Self::Discovery,
            TransportPhase::Establishment => Self::Establishment,
            TransportPhase::Transfer => Self::Transfer,
            TransportPhase::Termination => Self::Termination,
        }
    }
}

/// Stack part that failed (blueprint sublayer).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Sublayer {
    Interaction,
    Access,
    Store,
    Operation,
    Encoding,
    Mapping,
    Domain,
    Location,
    Connection,
    Security,
    Framing,
    Multiplexing,
    Platform,
}

impl Sublayer {
    pub fn layer(self) -> &'static str {
        match self {
            Self::Interaction | Self::Access | Self::Store => "service",
            Self::Operation | Self::Encoding | Self::Mapping | Self::Domain => "integration",
            Self::Location
            | Self::Connection
            | Self::Security
            | Self::Framing
            | Self::Multiplexing => "transport",
            Self::Platform => "platform",
        }
    }
}

/// Normalized failure kind (maps from [`ErrorKind`] during migration).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FailureKind {
    Timeout,
    Unauthenticated,
    BadData,
    Unavailable,
    RateLimited,
    Permanent,
    Unknown,
}

impl FailureKind {
    pub fn from_error_kind(kind: ErrorKind) -> Self {
        match kind {
            ErrorKind::Timeout => Self::Timeout,
            ErrorKind::Authentication | ErrorKind::Unpaired => Self::Unauthenticated,
            ErrorKind::Validation => Self::BadData,
            ErrorKind::Transient
            | ErrorKind::Busy
            | ErrorKind::Unavailable
            | ErrorKind::Capacity => Self::Unavailable,
            ErrorKind::RateLimited => Self::RateLimited,
            ErrorKind::Permanent
            | ErrorKind::NotFound
            | ErrorKind::RefusedBeforeSend
            | ErrorKind::Locked
            | ErrorKind::Integrity => Self::Permanent,
        }
    }
}

/// Product-facing fault with blueprint fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failure {
    pub sublayer: Sublayer,
    pub phase: InteractionPhase,
    pub kind: FailureKind,
    pub retry: Recovery,
    pub outcome_known: Option<bool>,
    pub message: String,
}

impl Failure {
    /// Default `outcome_known` when the caller omits it (transport sublayers only).
    pub fn default_outcome_known(sublayer: Sublayer, phase: InteractionPhase) -> Option<bool> {
        if sublayer.layer() != "transport" {
            return None;
        }
        match phase {
            InteractionPhase::Transfer => Some(false),
            InteractionPhase::Discovery
            | InteractionPhase::Establishment
            | InteractionPhase::Termination => Some(true),
            InteractionPhase::Confirmation => None,
        }
    }

    pub fn from_classified(
        classified: &ClassifiedError,
        sublayer: Sublayer,
        phase: InteractionPhase,
    ) -> Self {
        let kind = FailureKind::from_error_kind(classified.kind);
        let outcome_known = Self::default_outcome_known(sublayer, phase);
        Self {
            sublayer,
            phase,
            kind,
            retry: classified.recovery(),
            outcome_known,
            message: classified.message.clone(),
        }
    }

    /// Build a failure with an explicit outcome override (e.g. TLS early data).
    pub fn with_outcome_known(mut self, outcome_known: bool) -> Self {
        self.outcome_known = Some(outcome_known);
        self
    }
}

/// Wrapper when multiple layers participate (logs, APIs).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IntegrationError {
    pub failure: Failure,
    pub protocol: Option<Protocol>,
}

impl IntegrationError {
    pub fn new(failure: Failure, protocol: Option<Protocol>) -> Self {
        Self { failure, protocol }
    }
}

impl ClassifiedError {
    pub fn failure(&self, phase: InteractionPhase) -> Failure {
        let sublayer = classify_from_protocol_layer(self.protocol.layer);
        Failure::from_classified(self, sublayer, phase)
    }

    pub fn integration_error(&self, phase: InteractionPhase) -> IntegrationError {
        IntegrationError::new(self.failure(phase), Some(self.protocol))
    }
}

impl<T: ProtocolError + ?Sized> FailureProjection for T {
    fn failure(&self, phase: InteractionPhase) -> Failure {
        self.classified().failure(phase)
    }
}

/// Extension for kit errors projecting to blueprint failures.
pub trait FailureProjection {
    fn failure(&self, phase: InteractionPhase) -> Failure;
}

pub fn classify_from_protocol_layer(layer: Layer) -> Sublayer {
    match layer {
        Layer::Direction => Sublayer::Interaction,
        Layer::Payload => Sublayer::Encoding,
        Layer::Session => Sublayer::Connection,
        Layer::Trust => Sublayer::Security,
        Layer::Discovery => Sublayer::Location,
        Layer::Timing => Sublayer::Multiplexing,
        Layer::Carriage => Sublayer::Framing,
        Layer::Wire => Sublayer::Connection,
        Layer::HostIo => Sublayer::Platform,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transport::protocol::Protocol;

    #[test]
    fn transport_transfer_timeout_outcome_unknown() {
        let classified = ClassifiedError::new(Protocol::HTTP, ErrorKind::Timeout, "timed out");
        let failure = Failure::from_classified(
            &classified,
            Sublayer::Framing,
            InteractionPhase::Transfer,
        );
        assert_eq!(failure.outcome_known, Some(false));
        assert_eq!(failure.kind, FailureKind::Timeout);
    }

    #[test]
    fn classified_maps_authentication() {
        let classified = ClassifiedError::new(Protocol::HAP, ErrorKind::Authentication, "denied");
        let failure = Failure::from_classified(
            &classified,
            Sublayer::Security,
            InteractionPhase::Establishment,
        );
        assert_eq!(failure.kind, FailureKind::Unauthenticated);
        assert_eq!(failure.retry, Recovery::Authenticate);
        assert_eq!(failure.outcome_known, Some(true));
    }

    #[test]
    fn transport_establishment_outcome_known() {
        let classified = ClassifiedError::new(Protocol::HTTP, ErrorKind::Timeout, "handshake");
        let failure = Failure::from_classified(
            &classified,
            Sublayer::Connection,
            InteractionPhase::Establishment,
        );
        assert_eq!(failure.outcome_known, Some(true));
    }
}