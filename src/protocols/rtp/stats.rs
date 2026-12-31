//! Host-facing receive stream counters beyond the inner realtime/buffered bags.

use crate::carriage::InboundCarriageCounters;

/// Playout scheduler counters and latest timing readings.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct PlayoutCounters {
    pub scheduled: u64,
    pub unscheduled: u64,
    pub resyncs: u64,
    pub ignored_outliers: u64,
    pub silence_frames: u64,
    pub skipped_frames: u64,
    pub dropped_packets: u64,
    pub error: Option<f64>,
    pub correction_ppm: f64,
    pub latency: Option<f64>,
    pub latency_capped: bool,
    pub latency_raised: bool,
}

/// Assembled realtime receive stream: inner receive counters, playout, and hold depth.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct RealtimeStreamCounters {
    pub receive: InboundCarriageCounters,
    pub playout: PlayoutCounters,
    pub held: usize,
}

/// Assembled buffered receive stream counters.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct BufferedStreamCounters {
    pub packets_opened: u64,
    pub packets_rejected: u64,
    pub packets_undecodable: u64,
    pub units_given_up: u64,
    pub packets_decoded: u64,
    pub packets_dropped: u64,
    pub packets_placed: u64,
    pub resyncs: u64,
    pub ignored_outliers: u64,
    pub silence_frames: u64,
    pub skipped_frames: u64,
    pub packets_played: u64,
    pub error_nanos: Option<i128>,
    pub offset_nanos: Option<i128>,
}

/// Poll assembled realtime stream counters.
pub trait RealtimeStreamSource {
    fn realtime_stream_counters(&self) -> RealtimeStreamCounters;
}

/// Poll assembled buffered stream counters.
pub trait BufferedStreamSource {
    fn buffered_stream_counters(&self) -> BufferedStreamCounters;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stream_counters_default_to_empty_receive_and_playout() {
        let stream = RealtimeStreamCounters::default();
        assert_eq!(stream.held, 0);
        assert_eq!(stream.receive.gaps_detected, 0);
        assert_eq!(stream.playout.dropped_packets, 0);
        assert_eq!(BufferedStreamCounters::default().packets_played, 0);
    }
}
