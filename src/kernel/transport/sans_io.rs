//! Sans-I/O transport stepping shared by protocol kits.

use std::time::Duration;

use crate::failure::Failure;

use super::phase::TransportPhase;
use super::vocabulary::TransportSublayer;

/// Input to one stepping call (caller supplies clock and socket bytes).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepContext<'a> {
    pub elapsed: Duration,
    pub input: &'a [u8],
}

impl<'a> StepContext<'a> {
    pub fn new(elapsed: Duration, input: &'a [u8]) -> Self {
        Self { elapsed, input }
    }
}

/// Output of one stepping call.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct StepOutput {
    pub transmit: Vec<Vec<u8>>,
    pub wake_at: Option<Duration>,
    pub events: Vec<StepEvent>,
}

/// Unit delivered to integration encoding or a classified failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StepEvent {
    Unit(Vec<u8>),
    Failed(Failure),
}

/// One transport sublayer state machine without sockets.
pub trait SansIoStep {
    fn sublayer(&self) -> TransportSublayer;

    fn poll(&mut self, ctx: StepContext<'_>) -> StepOutput;
}

/// Helper for steps that only schedule a wake without I/O.
pub fn wake_only(at: Duration) -> StepOutput {
    StepOutput {
        wake_at: Some(at),
        ..StepOutput::default()
    }
}

/// Fail fast when budget expired.
pub fn fail_timeout(
    sublayer: TransportSublayer,
    phase: TransportPhase,
    message: impl Into<String>,
) -> StepOutput {
    use crate::error::{ClassifiedError, ErrorKind};
    use crate::failure::FailureKind;
    use crate::transport::protocol::Protocol;

    let classified = ClassifiedError::new(Protocol::IOPP, ErrorKind::Timeout, message);
    let failure = Failure::from_classified(
        &classified,
        sublayer.to_failure_sublayer(),
        phase.into(),
    );
    debug_assert_eq!(failure.kind, FailureKind::Timeout);
    debug_assert_eq!(failure.sublayer, sublayer.to_failure_sublayer());
    StepOutput {
        events: vec![StepEvent::Failed(failure)],
        ..StepOutput::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::failure::Sublayer;

    struct IdleLocation;

    impl SansIoStep for IdleLocation {
        fn sublayer(&self) -> TransportSublayer {
            TransportSublayer::Location
        }

        fn poll(&mut self, _ctx: StepContext<'_>) -> StepOutput {
            StepOutput::default()
        }
    }

    #[test]
    fn idle_step_returns_empty() {
        let mut step = IdleLocation;
        let out = step.poll(StepContext::new(Duration::ZERO, &[]));
        assert!(out.transmit.is_empty());
        assert!(out.events.is_empty());
    }

    #[test]
    fn fail_timeout_sets_location_discovery() {
        let out = fail_timeout(
            TransportSublayer::Location,
            TransportPhase::Discovery,
            "browse timed out",
        );
        assert_eq!(out.events.len(), 1);
        if let StepEvent::Failed(f) = &out.events[0] {
            assert_eq!(f.sublayer, Sublayer::Location);
            assert_eq!(f.phase.as_str(), TransportPhase::Discovery.as_str());
            assert_eq!(f.outcome_known, Some(true));
        } else {
            panic!("expected failure event");
        }
    }
}