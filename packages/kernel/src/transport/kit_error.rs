//! Transport-kit failure projection (sublayer + phase).

use crate::error::{ClassifiedError, ProtocolError};
use crate::failure::{Failure, Sublayer};
use crate::transport::protocol::Protocol;
use super::phase::{is_transport_phase, TransportPhase};
use super::vocabulary::TransportSublayer;
use super::wire_fault::WireFault;

/// Protocol kits that own a transport sublayer implement this for blueprint [`Failure`] projection.
pub trait TransportKitError: ProtocolError {
    fn transport_sublayer(&self) -> TransportSublayer;

    fn transport_phase(&self) -> TransportPhase;

    fn transport_failure(&self) -> Failure {
        let phase = self.transport_phase();
        debug_assert!(
            is_transport_phase(phase),
            "transport failures must not use confirmation phase"
        );
        Failure::from_classified(
            &self.classified(),
            self.transport_sublayer().to_failure_sublayer(),
            phase.into(),
        )
    }
}

/// Map a [`WireFault`] plus kit protocol into classified failure phase for timeouts during discovery.
pub fn wire_fault_phase(fault: &WireFault) -> TransportPhase {
    match fault {
        WireFault::Timeout { .. } => TransportPhase::Transfer,
        WireFault::Transient { .. } | WireFault::Adapter { .. } => TransportPhase::Transfer,
    }
}

/// Map host/payload [`WireFault`] outcomes to blueprint [`Failure`] on the platform sublayer.
pub fn platform_wire_failure(protocol: Protocol, fault: &WireFault) -> Failure {
    let classified = ClassifiedError::new(protocol, fault.error_kind(), fault.detail());
    Failure::from_classified(
        &classified,
        Sublayer::Platform,
        TransportPhase::Transfer.into(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn platform_wire_failure_uses_platform_sublayer() {
        let fault = WireFault::adapter("device unavailable");
        let failure = platform_wire_failure(Protocol::WASAPI, &fault);
        assert_eq!(failure.sublayer, Sublayer::Platform);
        assert_eq!(failure.phase.as_str(), TransportPhase::Transfer.as_str());
        assert_eq!(failure.kind, crate::failure::FailureKind::Unavailable);
        assert_eq!(failure.outcome_known, None);
        assert_eq!(failure.message, "device unavailable");
    }

    #[test]
    fn platform_wire_timeout_kind() {
        let fault = WireFault::timeout("wait");
        let failure = platform_wire_failure(Protocol::ALAC, &fault);
        assert_eq!(failure.kind, crate::failure::FailureKind::Timeout);
        assert_eq!(failure.sublayer.layer(), "platform");
    }
}