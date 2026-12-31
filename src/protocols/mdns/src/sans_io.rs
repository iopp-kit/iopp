//! Sans-I/O location stepping for mDNS browse (adapter-driven).

use std::time::Duration;

use kernel::transport::{
    fail_timeout, Budget, SansIoStep, StepContext, StepEvent, StepOutput, TransportPhase,
    TransportSublayer,
};

use crate::PeerRecord;

/// Browse state machine: accumulate peer records until budget expires or adapter signals done.
#[derive(Debug, Default)]
pub struct BrowseStep {
    budget: Budget,
    started: bool,
    peers: Vec<PeerRecord>,
    done: bool,
}

impl BrowseStep {
    pub fn new(budget: Budget) -> Self {
        Self {
            budget,
            ..Self::default()
        }
    }

    pub fn peers(&self) -> &[PeerRecord] {
        &self.peers
    }

    pub fn ingest_peer(&mut self, record: PeerRecord) {
        self.peers.push(record);
    }

    pub fn finish(&mut self) {
        self.done = true;
    }
}

impl SansIoStep for BrowseStep {
    fn sublayer(&self) -> TransportSublayer {
        TransportSublayer::Location
    }

    fn poll(&mut self, ctx: StepContext<'_>) -> StepOutput {
        if !self.started {
            self.started = true;
        }
        if self.budget.expired(ctx.elapsed) {
            return fail_timeout(
                TransportSublayer::Location,
                TransportPhase::Discovery,
                "mDNS browse timed out",
            );
        }
        if self.done {
            if let Some(peer) = self.peers.first() {
                return StepOutput {
                    events: vec![StepEvent::Unit(peer.name.as_bytes().to_vec())],
                    ..StepOutput::default()
                };
            }
        }
        if !ctx.input.is_empty() {
            // Adapter may push synthetic discovery bytes; ignore for stub.
        }
        StepOutput {
            wake_at: Some(Duration::from_millis(1)),
            ..StepOutput::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use kernel::failure::Sublayer;
    use kernel::transport::{SansIoStep, StepContext, StepEvent, TransportSublayer};

    use super::*;

    #[test]
    fn browse_timeout_on_expired_budget() {
        let budget = Budget::new(Duration::from_millis(10));
        let mut step = BrowseStep::new(budget);
        let out = step.poll(StepContext::new(Duration::from_millis(10), &[]));
        assert_eq!(out.events.len(), 1);
        match &out.events[0] {
            StepEvent::Failed(f) => {
                assert_eq!(f.sublayer, Sublayer::Location);
                assert_eq!(f.phase.as_str(), "discovery");
            }
            other => panic!("expected failure, got {other:?}"),
        }
    }

    #[test]
    fn finish_emits_first_peer_unit() {
        let mut step = BrowseStep::new(Budget::new(Duration::from_secs(1)));
        step.ingest_peer(PeerRecord {
            name: "Speaker".into(),
            host: "10.0.0.1".into(),
            port: 7000,
            txt: vec![],
        });
        step.finish();
        let out = step.poll(StepContext::new(Duration::ZERO, &[]));
        assert_eq!(out.events.len(), 1);
        match &out.events[0] {
            StepEvent::Unit(bytes) => assert_eq!(bytes, b"Speaker"),
            other => panic!("expected unit, got {other:?}"),
        }
    }

    #[test]
    fn sublayer_is_location() {
        let step = BrowseStep::new(Budget::default());
        assert_eq!(step.sublayer(), TransportSublayer::Location);
    }
}