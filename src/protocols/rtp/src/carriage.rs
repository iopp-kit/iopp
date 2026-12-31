//! Framing health: integrator-facing replay / loss counters and stress tiers.
//!
//! Protocol libraries expose rich per-role statistics. This module publishes the
//! full push-out, push-in, and buffered counter shapes plus rates and stress tiers.
//! Type names keep the historical `Push*` / `Inbound*` / `carriage` spellings so
//! adapters stay compatible; blueprint directions are **push out** and **push in**.

use std::time::{Duration, Instant};

/// Default wall-clock interval between carriage rate samples (products may override).
pub const DEFAULT_SAMPLE_INTERVAL: Duration = Duration::from_secs(60);

/// Receiver replay requests per minute at or above this → [`CarriageStress::Busy`]
/// when no unrecoverable signal (push path).
pub const BUSY_REPLAY_REQ_PER_MIN: f64 = 8.0;
/// At or above this → [`CarriageStress::Lossy`] on push path even without unavailable replies.
pub const LOSSY_REPLAY_REQ_PER_MIN: f64 = 20.0;

/// Inbound gap detections per minute at or above this → `Busy` (receive path).
pub const BUSY_INBOUND_GAP_PER_MIN: f64 = 8.0;
/// Inbound gap detections per minute at or above this → `Lossy` (receive path).
pub const LOSSY_INBOUND_GAP_PER_MIN: f64 = 20.0;

/// Push path: full sender carriage counters (replay plus diagnostics).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ReplayCounters {
    pub packets_built: u64,
    pub sync_packets: u64,
    pub retransmit_requests: u64,
    pub packets_requested: u64,
    pub packets_retransmitted: u64,
    pub replies_displaced: u64,
    pub replies_over_budget: u64,
    pub replies_unavailable: u64,
    pub replies_queued: u64,
    pub control_other: u64,
    pub control_foreign: u64,
    pub skipped: u64,
}

impl ReplayCounters {
    fn any_decreased(self, prev: Self) -> bool {
        self.packets_built < prev.packets_built
            || self.sync_packets < prev.sync_packets
            || self.retransmit_requests < prev.retransmit_requests
            || self.packets_requested < prev.packets_requested
            || self.packets_retransmitted < prev.packets_retransmitted
            || self.replies_displaced < prev.replies_displaced
            || self.replies_over_budget < prev.replies_over_budget
            || self.replies_unavailable < prev.replies_unavailable
            || self.replies_queued < prev.replies_queued
            || self.control_other < prev.control_other
            || self.control_foreign < prev.control_foreign
            || self.skipped < prev.skipped
    }
}

/// Receive path: full receiver carriage counters.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct InboundCarriageCounters {
    pub packets_opened: u64,
    pub packets_rejected: u64,
    pub packets_late: u64,
    pub gaps_detected: u64,
    pub retransmit_requests: u64,
    pub packets_retransmitted: u64,
    pub packets_concealed: u64,
    pub packets_played: u64,
    pub sync_packets: u64,
    pub resyncs: u64,
    pub packets_unplaced: u64,
}

impl InboundCarriageCounters {
    fn any_decreased(self, prev: Self) -> bool {
        self.packets_opened < prev.packets_opened
            || self.packets_rejected < prev.packets_rejected
            || self.packets_late < prev.packets_late
            || self.gaps_detected < prev.gaps_detected
            || self.retransmit_requests < prev.retransmit_requests
            || self.packets_retransmitted < prev.packets_retransmitted
            || self.packets_concealed < prev.packets_concealed
            || self.packets_played < prev.packets_played
            || self.sync_packets < prev.sync_packets
            || self.resyncs < prev.resyncs
            || self.packets_unplaced < prev.packets_unplaced
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CarriageStress {
    Normal,
    Busy,
    Lossy,
}

impl CarriageStress {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Busy => "busy",
            Self::Lossy => "lossy",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PushCarriageRates {
    pub replay_req_per_min: f64,
    pub unavailable_per_min: f64,
    pub retransmitted_per_min: f64,
    pub over_budget_per_min: f64,
    pub stress: CarriageStress,
}

/// One completed push-path sample window (rates plus the counters they came from).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PushCarriageSample {
    pub rates: PushCarriageRates,
    pub prev: ReplayCounters,
    pub current: ReplayCounters,
    pub window_secs: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InboundCarriageRates {
    pub gaps_per_min: f64,
    pub late_per_min: f64,
    pub concealed_per_min: f64,
    pub replay_req_per_min: f64,
    pub retransmitted_per_min: f64,
    pub stress: CarriageStress,
}

/// One completed inbound sample window (rates plus the counters they came from).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InboundCarriageSample {
    pub rates: InboundCarriageRates,
    pub prev: InboundCarriageCounters,
    pub current: InboundCarriageCounters,
    pub window_secs: f64,
}

/// Buffered receive-path counters.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BufferedCarriageCounters {
    pub packets_opened: u64,
    pub packets_rejected: u64,
    pub packets_flushed: u64,
}

/// Poll push-path replay counters from a realtime sender (adapter implements).
pub trait PushReplaySource {
    fn push_replay_counters(&self) -> ReplayCounters;
}

/// Poll receive-path carriage counters from a realtime receiver pipeline.
pub trait InboundCarriageSource {
    fn inbound_carriage_counters(&self) -> InboundCarriageCounters;
}

/// Poll buffered receive-path counters.
pub trait BufferedCarriageSource {
    fn buffered_carriage_counters(&self) -> BufferedCarriageCounters;
}

fn delta_u64(current: u64, prev: u64) -> u64 {
    current.saturating_sub(prev)
}

fn per_minute(delta: u64, window_secs: f64) -> f64 {
    let mins = (window_secs / 60.0).max(1.0 / 60.0);
    delta as f64 / mins
}

pub fn classify_push_carriage_stress(
    replay_req_per_min: f64,
    unavailable_per_min: f64,
) -> CarriageStress {
    if unavailable_per_min > 0.0 || replay_req_per_min >= LOSSY_REPLAY_REQ_PER_MIN {
        CarriageStress::Lossy
    } else if replay_req_per_min >= BUSY_REPLAY_REQ_PER_MIN {
        CarriageStress::Busy
    } else {
        CarriageStress::Normal
    }
}

pub fn classify_inbound_carriage_stress(
    gaps_per_min: f64,
    concealed_per_min: f64,
    replay_req_per_min: f64,
) -> CarriageStress {
    if concealed_per_min > 0.0
        || gaps_per_min >= LOSSY_INBOUND_GAP_PER_MIN
        || replay_req_per_min >= LOSSY_REPLAY_REQ_PER_MIN
    {
        CarriageStress::Lossy
    } else if gaps_per_min >= BUSY_INBOUND_GAP_PER_MIN
        || replay_req_per_min >= BUSY_REPLAY_REQ_PER_MIN
    {
        CarriageStress::Busy
    } else {
        CarriageStress::Normal
    }
}

pub fn push_carriage_rates_from_delta(
    prev: ReplayCounters,
    current: ReplayCounters,
    window_secs: f64,
) -> PushCarriageRates {
    let replay_req = per_minute(
        delta_u64(current.retransmit_requests, prev.retransmit_requests),
        window_secs,
    );
    let unavailable = per_minute(
        delta_u64(current.replies_unavailable, prev.replies_unavailable),
        window_secs,
    );
    let retransmitted = per_minute(
        delta_u64(current.packets_retransmitted, prev.packets_retransmitted),
        window_secs,
    );
    let over_budget = per_minute(
        delta_u64(current.replies_over_budget, prev.replies_over_budget),
        window_secs,
    );
    let stress = classify_push_carriage_stress(replay_req, unavailable);
    PushCarriageRates {
        replay_req_per_min: replay_req,
        unavailable_per_min: unavailable,
        retransmitted_per_min: retransmitted,
        over_budget_per_min: over_budget,
        stress,
    }
}

pub fn inbound_carriage_rates_from_delta(
    prev: InboundCarriageCounters,
    current: InboundCarriageCounters,
    window_secs: f64,
) -> InboundCarriageRates {
    let gaps = per_minute(
        delta_u64(current.gaps_detected, prev.gaps_detected),
        window_secs,
    );
    let late = per_minute(
        delta_u64(current.packets_late, prev.packets_late),
        window_secs,
    );
    let concealed = per_minute(
        delta_u64(current.packets_concealed, prev.packets_concealed),
        window_secs,
    );
    let replay_req = per_minute(
        delta_u64(current.retransmit_requests, prev.retransmit_requests),
        window_secs,
    );
    let retransmitted = per_minute(
        delta_u64(current.packets_retransmitted, prev.packets_retransmitted),
        window_secs,
    );
    let stress = classify_inbound_carriage_stress(gaps, concealed, replay_req);
    InboundCarriageRates {
        gaps_per_min: gaps,
        late_per_min: late,
        concealed_per_min: concealed,
        replay_req_per_min: replay_req,
        retransmitted_per_min: retransmitted,
        stress,
    }
}

/// Wall-clock sampler: first call establishes baseline; returns rates after `interval`.
/// Counter resets (any field decreases) re-baseline and yield no sample.
#[derive(Debug, Clone)]
pub struct PushCarriageSampler {
    baseline: Option<ReplayCounters>,
    last_sample_at: Option<Instant>,
    interval: Duration,
}

impl Default for PushCarriageSampler {
    fn default() -> Self {
        Self::new(DEFAULT_SAMPLE_INTERVAL)
    }
}

impl PushCarriageSampler {
    pub fn new(interval: Duration) -> Self {
        Self {
            baseline: None,
            last_sample_at: None,
            interval,
        }
    }

    pub fn reset(&mut self) {
        *self = Self::new(self.interval);
    }

    pub fn maybe_sample(
        &mut self,
        current: ReplayCounters,
        now: Instant,
    ) -> Option<PushCarriageSample> {
        if let Some(prev) = self.baseline {
            if current.any_decreased(prev) {
                self.baseline = Some(current);
                self.last_sample_at = Some(now);
                return None;
            }
        } else {
            self.baseline = Some(current);
            self.last_sample_at = Some(now);
            return None;
        }
        let elapsed = self.last_sample_at?;
        let dt = now.saturating_duration_since(elapsed);
        if dt < self.interval {
            return None;
        }
        let prev = self.baseline.replace(current).unwrap();
        self.last_sample_at = Some(now);
        let window_secs = dt.as_secs_f64();
        let rates = push_carriage_rates_from_delta(prev, current, window_secs);
        Some(PushCarriageSample {
            rates,
            prev,
            current,
            window_secs,
        })
    }
}

/// Same sampling contract as [`PushCarriageSampler`] for the receive path.
#[derive(Debug, Clone)]
pub struct InboundCarriageSampler {
    baseline: Option<InboundCarriageCounters>,
    last_sample_at: Option<Instant>,
    interval: Duration,
}

impl Default for InboundCarriageSampler {
    fn default() -> Self {
        Self::new(DEFAULT_SAMPLE_INTERVAL)
    }
}

impl InboundCarriageSampler {
    pub fn new(interval: Duration) -> Self {
        Self {
            baseline: None,
            last_sample_at: None,
            interval,
        }
    }

    pub fn reset(&mut self) {
        *self = Self::new(self.interval);
    }

    pub fn maybe_sample(
        &mut self,
        current: InboundCarriageCounters,
        now: Instant,
    ) -> Option<InboundCarriageSample> {
        if let Some(prev) = self.baseline {
            if current.any_decreased(prev) {
                self.baseline = Some(current);
                self.last_sample_at = Some(now);
                return None;
            }
        } else {
            self.baseline = Some(current);
            self.last_sample_at = Some(now);
            return None;
        }
        let elapsed = self.last_sample_at?;
        let dt = now.saturating_duration_since(elapsed);
        if dt < self.interval {
            return None;
        }
        let prev = self.baseline.replace(current).unwrap();
        self.last_sample_at = Some(now);
        let window_secs = dt.as_secs_f64();
        let rates = inbound_carriage_rates_from_delta(prev, current, window_secs);
        Some(InboundCarriageSample {
            rates,
            prev,
            current,
            window_secs,
        })
    }
}

/// Recommended structured log fields for push-path samples (products add their own prefix).
pub fn format_push_carriage_detail(rates: &PushCarriageRates) -> String {
    format!(
        "rt_req_per_min={:.1} unavailable_per_min={:.1} retransmitted_per_min={:.1} over_budget_per_min={:.1} stress={}",
        rates.replay_req_per_min,
        rates.unavailable_per_min,
        rates.retransmitted_per_min,
        rates.over_budget_per_min,
        rates.stress.as_str(),
    )
}

/// Diagnostic push-path rates (log when [`CarriageStress`] is not [`CarriageStress::Normal`]).
pub fn format_push_carriage_diagnostic_detail(
    prev: ReplayCounters,
    current: ReplayCounters,
    window_secs: f64,
) -> String {
    format!(
        "packets_built_per_min={:.1} sync_per_min={:.1} packets_requested_per_min={:.1} displaced_per_min={:.1} replies_queued={} control_other_per_min={:.1} control_foreign_per_min={:.1} skipped_per_min={:.1}",
        per_minute(delta_u64(current.packets_built, prev.packets_built), window_secs),
        per_minute(delta_u64(current.sync_packets, prev.sync_packets), window_secs),
        per_minute(delta_u64(current.packets_requested, prev.packets_requested), window_secs),
        per_minute(delta_u64(current.replies_displaced, prev.replies_displaced), window_secs),
        current.replies_queued,
        per_minute(delta_u64(current.control_other, prev.control_other), window_secs),
        per_minute(delta_u64(current.control_foreign, prev.control_foreign), window_secs),
        per_minute(delta_u64(current.skipped, prev.skipped), window_secs),
    )
}

pub fn format_inbound_carriage_detail(rates: &InboundCarriageRates) -> String {
    format!(
        "gaps_per_min={:.1} late_per_min={:.1} concealed_per_min={:.1} rt_req_per_min={:.1} retransmitted_per_min={:.1} stress={}",
        rates.gaps_per_min,
        rates.late_per_min,
        rates.concealed_per_min,
        rates.replay_req_per_min,
        rates.retransmitted_per_min,
        rates.stress.as_str(),
    )
}

/// Diagnostic inbound rates when [`CarriageStress`] is not [`CarriageStress::Normal`].
pub fn format_inbound_carriage_diagnostic_detail(
    prev: InboundCarriageCounters,
    current: InboundCarriageCounters,
    window_secs: f64,
) -> String {
    format!(
        "packets_opened_per_min={:.1} rejected_per_min={:.1} sync_per_min={:.1} resyncs_per_min={:.1} unplaced_per_min={:.1} played_per_min={:.1}",
        per_minute(delta_u64(current.packets_opened, prev.packets_opened), window_secs),
        per_minute(delta_u64(current.packets_rejected, prev.packets_rejected), window_secs),
        per_minute(delta_u64(current.sync_packets, prev.sync_packets), window_secs),
        per_minute(delta_u64(current.resyncs, prev.resyncs), window_secs),
        per_minute(delta_u64(current.packets_unplaced, prev.packets_unplaced), window_secs),
        per_minute(delta_u64(current.packets_played, prev.packets_played), window_secs),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classify_push_at_busy_threshold_returns_busy() {
        assert_eq!(
            classify_push_carriage_stress(BUSY_REPLAY_REQ_PER_MIN, 0.0),
            CarriageStress::Busy
        );
    }

    #[test]
    fn classify_push_below_busy_threshold_returns_normal() {
        assert_eq!(
            classify_push_carriage_stress(BUSY_REPLAY_REQ_PER_MIN - 0.1, 0.0),
            CarriageStress::Normal
        );
    }

    #[test]
    fn classify_push_any_unavailable_returns_lossy() {
        assert_eq!(
            classify_push_carriage_stress(0.5, 0.1),
            CarriageStress::Lossy
        );
    }

    #[test]
    fn classify_push_at_lossy_threshold_returns_lossy() {
        assert_eq!(
            classify_push_carriage_stress(LOSSY_REPLAY_REQ_PER_MIN, 0.0),
            CarriageStress::Lossy
        );
    }

    #[test]
    fn push_rates_from_two_minute_window_returns_per_minute() {
        let prev = ReplayCounters::default();
        let current = ReplayCounters {
            retransmit_requests: 16,
            ..Default::default()
        };
        let rates = push_carriage_rates_from_delta(prev, current, 120.0);
        assert!((rates.replay_req_per_min - 8.0).abs() < 0.01);
        assert_eq!(rates.stress, CarriageStress::Busy);
    }

    #[test]
    fn push_sampler_before_interval_returns_none() {
        let mut sampler = PushCarriageSampler::default();
        let t0 = Instant::now();
        assert!(sampler
            .maybe_sample(ReplayCounters::default(), t0)
            .is_none());
        assert!(sampler
            .maybe_sample(
                ReplayCounters {
                    retransmit_requests: 8,
                    ..Default::default()
                },
                t0 + Duration::from_secs(30),
            )
            .is_none());
    }

    #[test]
    fn push_sampler_after_interval_returns_busy_rates() {
        let mut sampler = PushCarriageSampler::default();
        let t0 = Instant::now();
        assert!(sampler
            .maybe_sample(ReplayCounters::default(), t0)
            .is_none());
        let sample = sampler
            .maybe_sample(
                ReplayCounters {
                    retransmit_requests: 16,
                    ..Default::default()
                },
                t0 + Duration::from_secs(120),
            )
            .expect("window elapsed");
        assert!((sample.rates.replay_req_per_min - 8.0).abs() < 0.01);
        assert_eq!(sample.rates.stress, CarriageStress::Busy);
    }

    #[test]
    fn format_push_diagnostic_includes_sync_field() {
        let prev = ReplayCounters::default();
        let current = ReplayCounters {
            sync_packets: 60,
            control_foreign: 1,
            ..Default::default()
        };
        let detail = format_push_carriage_diagnostic_detail(prev, current, 60.0);
        assert!(detail.contains("sync_per_min="));
        assert!(detail.contains("control_foreign_per_min="));
    }

    #[test]
    fn push_sampler_counter_reset_rebaselines_without_sample() {
        let mut sampler = PushCarriageSampler::default();
        let t0 = Instant::now();
        sampler.maybe_sample(
            ReplayCounters {
                retransmit_requests: 40,
                ..Default::default()
            },
            t0,
        );
        assert!(sampler
            .maybe_sample(ReplayCounters::default(), t0 + Duration::from_secs(90))
            .is_none());
    }

    #[test]
    fn classify_inbound_any_concealed_returns_lossy() {
        assert_eq!(
            classify_inbound_carriage_stress(0.0, 0.1, 0.0),
            CarriageStress::Lossy
        );
    }

    #[test]
    fn inbound_sampler_after_interval_returns_rates() {
        let mut sampler = InboundCarriageSampler::default();
        let t0 = Instant::now();
        assert!(sampler
            .maybe_sample(InboundCarriageCounters::default(), t0)
            .is_none());
        let sample = sampler
            .maybe_sample(
                InboundCarriageCounters {
                    gaps_detected: 16,
                    ..Default::default()
                },
                t0 + Duration::from_secs(120),
            )
            .expect("window elapsed");
        assert!((sample.rates.gaps_per_min - 8.0).abs() < 0.01);
        assert_eq!(sample.rates.stress, CarriageStress::Busy);
    }

    #[test]
    fn format_push_detail_includes_stress_keyword() {
        let rates = PushCarriageRates {
            replay_req_per_min: 1.0,
            unavailable_per_min: 0.0,
            retransmitted_per_min: 1.0,
            over_budget_per_min: 0.0,
            stress: CarriageStress::Normal,
        };
        let detail = format_push_carriage_detail(&rates);
        assert!(detail.contains("stress=normal"));
        assert!(detail.contains("rt_req_per_min="));
    }

    #[test]
    fn format_inbound_detail_includes_gaps_field() {
        let rates = InboundCarriageRates {
            gaps_per_min: 1.0,
            late_per_min: 0.0,
            concealed_per_min: 0.0,
            replay_req_per_min: 0.0,
            retransmitted_per_min: 0.0,
            stress: CarriageStress::Normal,
        };
        assert!(format_inbound_carriage_detail(&rates).contains("gaps_per_min="));
    }

    struct FixedPush(ReplayCounters);

    impl PushReplaySource for FixedPush {
        fn push_replay_counters(&self) -> ReplayCounters {
            self.0
        }
    }

    #[test]
    fn push_replay_source_fake_returns_counters() {
        let src = FixedPush(ReplayCounters {
            retransmit_requests: 3,
            ..Default::default()
        });
        assert_eq!(src.push_replay_counters().retransmit_requests, 3);
    }
}
