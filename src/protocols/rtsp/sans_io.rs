//! RTSP session sans-I/O stepping.

use kernel::transport::{SansIoStep, StepContext, StepOutput, TransportSublayer};
use kernel::{Initiation, Transmission};

use crate::error::RtspError;
use crate::SessionPhase;

/// Multiplexing/framing handshake placeholder: adapters drive `SessionControl`; this step reports phase.
#[derive(Debug, Clone, Copy)]
pub struct SessionStep {
    phase: SessionPhase,
}

impl SessionStep {
    pub fn new(phase: SessionPhase) -> Self {
        Self { phase }
    }

    pub fn phase(&self) -> SessionPhase {
        self.phase
    }

    /// AirPlay RTSP sessions are **push out** (sender) or **push in** (receiver / commands).
    pub fn validate_transfer(
        transmission: Transmission,
        initiation: Initiation,
    ) -> Result<(), RtspError> {
        match (transmission, initiation) {
            (Transmission::Outbound, Initiation::Push)
            | (Transmission::Inbound, Initiation::Push) => Ok(()),
            _ => Err(RtspError::Direction),
        }
    }
}

impl Default for SessionStep {
    fn default() -> Self {
        Self {
            phase: SessionPhase::Idle,
        }
    }
}

impl SansIoStep for SessionStep {
    fn sublayer(&self) -> TransportSublayer {
        TransportSublayer::Multiplexing
    }

    fn poll(&mut self, _ctx: StepContext<'_>) -> StepOutput {
        StepOutput::default()
    }
}

#[cfg(test)]
mod tests {
    use kernel::transport::{SansIoStep, StepContext, TransportSublayer};
    use kernel::{Initiation, Transmission};

    use super::*;

    #[test]
    fn session_step_multiplexing_sublayer() {
        let step = SessionStep::default();
        assert_eq!(step.sublayer(), TransportSublayer::Multiplexing);
    }

    #[test]
    fn poll_returns_empty_output() {
        let mut step = SessionStep::default();
        let out = step.poll(StepContext::new(std::time::Duration::ZERO, &[]));
        assert!(out.transmit.is_empty());
        assert!(out.events.is_empty());
        assert!(out.wake_at.is_none());
    }

    #[test]
    fn validate_transfer_accepts_push_out_and_push_in() {
        SessionStep::validate_transfer(Transmission::Outbound, Initiation::Push).unwrap();
        SessionStep::validate_transfer(Transmission::Inbound, Initiation::Push).unwrap();
        assert!(SessionStep::validate_transfer(Transmission::Inbound, Initiation::Pull).is_err());
        assert!(SessionStep::validate_transfer(Transmission::Outbound, Initiation::Pull).is_err());
    }
}
