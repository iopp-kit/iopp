//! Sans-io RTP framing ports. Sockets and vendor runtimes stay in adapters.

use std::time::Duration;

use crate::carriage::{InboundCarriageCounters, ReplayCounters};
use crate::control::{ControlInput, TransmitKind};
use crate::error::RtpError;
use crate::stats::{BufferedStreamCounters, RealtimeStreamCounters};

/// One control-port datagram ready to send. Destination addressing stays in adapters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ControlTransmit {
    pub kind: TransmitKind,
    pub data: Vec<u8>,
}

/// What a realtime sender should do next.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RealtimeAction {
    Send(ControlTransmit),
    Audio,
    Wait(Duration),
}

/// Push-out realtime sender: control in, paced audio/control out, full stats.
pub trait PushRealtime {
    fn receive_control(&mut self, datagram: &[u8]) -> ControlInput;
    fn next_action(&mut self, now: Duration, ntp_bits: u64) -> RealtimeAction;
    fn audio_packet(&mut self) -> Result<Vec<u8>, RtpError>;
    fn push_stats(&self) -> ReplayCounters;
}

/// Push-in realtime pipeline: datagrams in, full stream stats out.
pub trait ReceiveRealtime {
    fn on_data(&mut self, datagram: &[u8]) -> Result<(), RtpError>;
    fn on_control(&mut self, datagram: &[u8]) -> Result<(), RtpError>;
    fn retransmit_requests(&mut self, now: Duration) -> Vec<Vec<u8>>;
    fn stream_stats(&self) -> RealtimeStreamCounters;
    fn receive_stats(&self) -> InboundCarriageCounters {
        self.stream_stats().receive
    }
}

/// Push-in buffered pipeline.
pub trait ReceiveBuffered {
    fn on_bytes(&mut self, bytes: &[u8]) -> Result<(), RtpError>;
    fn stream_stats(&self) -> BufferedStreamCounters;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::control::ControlInput;

    struct IdlePush;

    impl PushRealtime for IdlePush {
        fn receive_control(&mut self, _datagram: &[u8]) -> ControlInput {
            ControlInput::Other
        }
        fn next_action(&mut self, _now: Duration, _ntp_bits: u64) -> RealtimeAction {
            RealtimeAction::Wait(Duration::from_millis(10))
        }
        fn audio_packet(&mut self) -> Result<Vec<u8>, RtpError> {
            Ok(Vec::new())
        }
        fn push_stats(&self) -> ReplayCounters {
            ReplayCounters::default()
        }
    }

    #[test]
    fn idle_push_waits_and_reports_zero_stats() {
        let mut push = IdlePush;
        assert_eq!(
            push.next_action(Duration::ZERO, 0),
            RealtimeAction::Wait(Duration::from_millis(10))
        );
        assert_eq!(push.push_stats().packets_built, 0);
        assert_eq!(push.receive_control(&[]), ControlInput::Other);
    }
}
