//! RTP framing sans-I/O step.

use kernel::transport::{SansIoStep, StepContext, StepEvent, StepOutput, TransportSublayer};

use kernel::ProtocolError;

use crate::packet::RtpPacket;

/// Decode one RTP datagram per poll when input is non-empty.
#[derive(Debug, Default)]
pub struct FramingStep;

impl FramingStep {
    pub fn new() -> Self {
        Self
    }
}

impl SansIoStep for FramingStep {
    fn sublayer(&self) -> TransportSublayer {
        TransportSublayer::Framing
    }

    fn poll(&mut self, ctx: StepContext<'_>) -> StepOutput {
        if ctx.input.is_empty() {
            return StepOutput::default();
        }
        match RtpPacket::decode(ctx.input) {
            Ok(packet) => StepOutput {
                events: vec![StepEvent::Unit(packet.payload.clone())],
                ..StepOutput::default()
            },
            Err(err) => {
                let classified = err.classified();
                let failure = kernel::failure::Failure::from_classified(
                    &classified,
                    TransportSublayer::Framing.to_failure_sublayer(),
                    kernel::Phase::Transfer,
                );
                StepOutput {
                    events: vec![StepEvent::Failed(failure)],
                    ..StepOutput::default()
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kernel::transport::SansIoStep;

    #[test]
    fn framing_step_emits_unit_on_valid_packet() {
        let mut step = FramingStep::new();
        let out = step.poll(StepContext::new(
            std::time::Duration::ZERO,
            &[0x80, 0x60, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0],
        ));
        assert_eq!(out.events.len(), 1);
    }
}