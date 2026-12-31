//! Flow performance measurement for AirPlay tuning.
//!
//! Carriage health samplers report replay and loss stress. This module adds
//! throughput, playout drops, a shorter tuning interval, and a bottleneck hint
//! so products can tell LAN replay pressure from local sender or playout issues.
//! Kernel layer fusion (**062**) is a message-family optimization and is not
//! used here.

use std::time::{Duration, Instant};

use crate::carriage::{
    format_inbound_carriage_detail, format_inbound_carriage_diagnostic_detail,
    format_push_carriage_detail, format_push_carriage_diagnostic_detail,
    inbound_carriage_rates_from_delta, push_carriage_rates_from_delta, CarriageStress,
    InboundCarriageCounters, InboundCarriageRates, InboundCarriageSampler, PushCarriageRates,
    PushCarriageSampler, ReplayCounters, DEFAULT_SAMPLE_INTERVAL,
};
use crate::stats::{PlayoutCounters, RealtimeStreamCounters};

/// Shorter wall-clock interval while tuning a live session (default health sampling stays 60s).
pub const TUNING_SAMPLE_INTERVAL: Duration = Duration::from_secs(5);

/// Where a completed sample window points for tuning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlowPerfFocus {
    /// No packets moved in the window.
    Idle,
    /// Throughput is moving and stress is normal.
    Healthy,
    /// Replay or loss stress is busy/lossy (LAN / peer pressure).
    ReplayPressure,
    /// Sender skipped packets or overran reply budget while stress is otherwise normal.
    LocalBackpressure,
    /// Receiver playout dropped or skipped frames while carriage stress is otherwise normal.
    PlayoutDrops,
}

impl FlowPerfFocus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Healthy => "healthy",
            Self::ReplayPressure => "replay_pressure",
            Self::LocalBackpressure => "local_backpressure",
            Self::PlayoutDrops => "playout_drops",
        }
    }
}

/// Push-out (sender) rates for one sample window.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PushOutPerfRates {
    pub packets_built_per_min: f64,
    pub skipped_per_min: f64,
    pub over_budget_per_min: f64,
    pub displaced_per_min: f64,
    pub carriage: PushCarriageRates,
    pub focus: FlowPerfFocus,
}

/// One completed push-out measurement window.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PushOutPerfSample {
    pub rates: PushOutPerfRates,
    pub prev: ReplayCounters,
    pub current: ReplayCounters,
    pub window_secs: f64,
}

impl PushOutPerfSample {
    /// Extra carriage fields when [`FlowPerfFocus`] is not healthy (win2ap `network_stats_diag`).
    pub fn diagnostic_detail(&self) -> Option<String> {
        match self.rates.focus {
            FlowPerfFocus::Healthy | FlowPerfFocus::Idle => None,
            _ => Some(format_push_carriage_diagnostic_detail(
                self.prev,
                self.current,
                self.window_secs,
            )),
        }
    }
}

/// Push-out framing health at the default health interval (60s).
///
/// Abstracts the sampling + stress + diagnostic pattern used by win2ap `NetworkStatsTracker`
/// without product log prefixes or tray cooldown.
#[derive(Debug, Clone)]
pub struct PushOutHealthSample {
    pub rates: PushCarriageRates,
    pub diagnostic_detail: Option<String>,
    pub window_secs: f64,
}

#[derive(Debug, Clone)]
pub struct PushOutHealthReporter {
    sampler: PushCarriageSampler,
}

impl Default for PushOutHealthReporter {
    fn default() -> Self {
        Self::new()
    }
}

impl PushOutHealthReporter {
    pub fn new() -> Self {
        Self {
            sampler: PushCarriageSampler::default(),
        }
    }

    pub fn with_interval(interval: Duration) -> Self {
        Self {
            sampler: PushCarriageSampler::new(interval),
        }
    }

    pub fn reset(&mut self) {
        self.sampler.reset();
    }

    pub fn maybe_sample(
        &mut self,
        current: ReplayCounters,
        now: Instant,
    ) -> Option<PushOutHealthSample> {
        let window = self.sampler.maybe_sample(current, now)?;
        let diagnostic_detail = if window.rates.stress == CarriageStress::Normal {
            None
        } else {
            Some(format_push_carriage_diagnostic_detail(
                window.prev,
                window.current,
                window.window_secs,
            ))
        };
        Some(PushOutHealthSample {
            rates: window.rates,
            diagnostic_detail,
            window_secs: window.window_secs,
        })
    }

    pub fn format_framing_detail(sample: &PushOutHealthSample) -> String {
        format_push_carriage_detail(&sample.rates)
    }
}

/// Push-in framing health at the default health interval (60s).
#[derive(Debug, Clone)]
pub struct PushInHealthSample {
    pub rates: InboundCarriageRates,
    pub diagnostic_detail: Option<String>,
    pub window_secs: f64,
}

#[derive(Debug, Clone)]
pub struct PushInHealthReporter {
    sampler: InboundCarriageSampler,
}

impl Default for PushInHealthReporter {
    fn default() -> Self {
        Self::new()
    }
}

impl PushInHealthReporter {
    pub fn new() -> Self {
        Self {
            sampler: InboundCarriageSampler::default(),
        }
    }

    pub fn with_interval(interval: Duration) -> Self {
        Self {
            sampler: InboundCarriageSampler::new(interval),
        }
    }

    pub fn reset(&mut self) {
        self.sampler.reset();
    }

    pub fn maybe_sample(
        &mut self,
        current: InboundCarriageCounters,
        now: Instant,
    ) -> Option<PushInHealthSample> {
        let window = self.sampler.maybe_sample(current, now)?;
        let diagnostic_detail = if window.rates.stress == CarriageStress::Normal {
            None
        } else {
            Some(format_inbound_carriage_diagnostic_detail(
                window.prev,
                window.current,
                window.window_secs,
            ))
        };
        Some(PushInHealthSample {
            rates: window.rates,
            diagnostic_detail,
            window_secs: window.window_secs,
        })
    }

    pub fn format_framing_detail(sample: &PushInHealthSample) -> String {
        format_inbound_carriage_detail(&sample.rates)
    }
}

/// Push-in (receiver) rates for one sample window.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PushInPerfRates {
    pub packets_opened_per_min: f64,
    pub packets_played_per_min: f64,
    pub dropped_packets_per_min: f64,
    pub skipped_frames_per_min: f64,
    pub carriage: InboundCarriageRates,
    pub playout_latency: Option<f64>,
    pub held: usize,
    pub focus: FlowPerfFocus,
}

/// One completed push-in measurement window.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PushInPerfSample {
    pub rates: PushInPerfRates,
    pub prev: RealtimeStreamCounters,
    pub current: RealtimeStreamCounters,
    pub window_secs: f64,
}

fn delta_u64(current: u64, prev: u64) -> u64 {
    current.saturating_sub(prev)
}

fn per_minute(delta: u64, window_secs: f64) -> f64 {
    let mins = (window_secs / 60.0).max(1.0 / 60.0);
    delta as f64 / mins
}

fn playout_decreased(current: PlayoutCounters, prev: PlayoutCounters) -> bool {
    current.scheduled < prev.scheduled
        || current.unscheduled < prev.unscheduled
        || current.resyncs < prev.resyncs
        || current.ignored_outliers < prev.ignored_outliers
        || current.silence_frames < prev.silence_frames
        || current.skipped_frames < prev.skipped_frames
        || current.dropped_packets < prev.dropped_packets
}

fn stream_decreased(current: RealtimeStreamCounters, prev: RealtimeStreamCounters) -> bool {
    current.receive.packets_opened < prev.receive.packets_opened
        || current.receive.packets_rejected < prev.receive.packets_rejected
        || current.receive.packets_late < prev.receive.packets_late
        || current.receive.gaps_detected < prev.receive.gaps_detected
        || current.receive.retransmit_requests < prev.receive.retransmit_requests
        || current.receive.packets_retransmitted < prev.receive.packets_retransmitted
        || current.receive.packets_concealed < prev.receive.packets_concealed
        || current.receive.packets_played < prev.receive.packets_played
        || current.receive.sync_packets < prev.receive.sync_packets
        || current.receive.resyncs < prev.receive.resyncs
        || current.receive.packets_unplaced < prev.receive.packets_unplaced
        || playout_decreased(current.playout, prev.playout)
}

/// Classify a push-out window for tuning.
pub fn classify_push_out_focus(
    packets_built_delta: u64,
    skipped_delta: u64,
    over_budget_delta: u64,
    displaced_delta: u64,
    stress: CarriageStress,
) -> FlowPerfFocus {
    if packets_built_delta == 0 {
        FlowPerfFocus::Idle
    } else if stress != CarriageStress::Normal {
        FlowPerfFocus::ReplayPressure
    } else if skipped_delta > 0 || over_budget_delta > 0 || displaced_delta > 0 {
        FlowPerfFocus::LocalBackpressure
    } else {
        FlowPerfFocus::Healthy
    }
}

/// Classify a push-in window for tuning.
pub fn classify_push_in_focus(
    packets_opened_delta: u64,
    dropped_delta: u64,
    skipped_frames_delta: u64,
    stress: CarriageStress,
) -> FlowPerfFocus {
    if packets_opened_delta == 0 {
        FlowPerfFocus::Idle
    } else if stress != CarriageStress::Normal {
        FlowPerfFocus::ReplayPressure
    } else if dropped_delta > 0 || skipped_frames_delta > 0 {
        FlowPerfFocus::PlayoutDrops
    } else {
        FlowPerfFocus::Healthy
    }
}

pub fn push_out_perf_rates_from_delta(
    prev: ReplayCounters,
    current: ReplayCounters,
    window_secs: f64,
) -> PushOutPerfRates {
    let carriage = push_carriage_rates_from_delta(prev, current, window_secs);
    let built = delta_u64(current.packets_built, prev.packets_built);
    let skipped = delta_u64(current.skipped, prev.skipped);
    let over_budget = delta_u64(current.replies_over_budget, prev.replies_over_budget);
    let displaced = delta_u64(current.replies_displaced, prev.replies_displaced);
    PushOutPerfRates {
        packets_built_per_min: per_minute(built, window_secs),
        skipped_per_min: per_minute(skipped, window_secs),
        over_budget_per_min: per_minute(over_budget, window_secs),
        displaced_per_min: per_minute(displaced, window_secs),
        carriage,
        focus: classify_push_out_focus(built, skipped, over_budget, displaced, carriage.stress),
    }
}

pub fn push_in_perf_rates_from_delta(
    prev: RealtimeStreamCounters,
    current: RealtimeStreamCounters,
    window_secs: f64,
) -> PushInPerfRates {
    let carriage =
        inbound_carriage_rates_from_delta(prev.receive, current.receive, window_secs);
    let opened = delta_u64(current.receive.packets_opened, prev.receive.packets_opened);
    let played = delta_u64(current.receive.packets_played, prev.receive.packets_played);
    let dropped = delta_u64(
        current.playout.dropped_packets,
        prev.playout.dropped_packets,
    );
    let skipped_frames = delta_u64(current.playout.skipped_frames, prev.playout.skipped_frames);
    PushInPerfRates {
        packets_opened_per_min: per_minute(opened, window_secs),
        packets_played_per_min: per_minute(played, window_secs),
        dropped_packets_per_min: per_minute(dropped, window_secs),
        skipped_frames_per_min: per_minute(skipped_frames, window_secs),
        carriage,
        playout_latency: current.playout.latency,
        held: current.held,
        focus: classify_push_in_focus(opened, dropped, skipped_frames, carriage.stress),
    }
}

/// Wall-clock sampler for push-out performance. First call baselines; later calls
/// emit a sample after `interval`. Counter resets re-baseline and yield no sample.
#[derive(Debug, Clone)]
pub struct PushOutPerfSampler {
    inner: PushCarriageSampler,
}

impl Default for PushOutPerfSampler {
    fn default() -> Self {
        Self::new(DEFAULT_SAMPLE_INTERVAL)
    }
}

impl PushOutPerfSampler {
    pub fn new(interval: Duration) -> Self {
        Self {
            inner: PushCarriageSampler::new(interval),
        }
    }

    /// Sampler with [`TUNING_SAMPLE_INTERVAL`].
    pub fn for_tuning() -> Self {
        Self::new(TUNING_SAMPLE_INTERVAL)
    }

    pub fn reset(&mut self) {
        self.inner.reset();
    }

    pub fn maybe_sample(
        &mut self,
        current: ReplayCounters,
        now: Instant,
    ) -> Option<PushOutPerfSample> {
        let sample = self.inner.maybe_sample(current, now)?;
        Some(PushOutPerfSample {
            rates: push_out_perf_rates_from_delta(sample.prev, sample.current, sample.window_secs),
            prev: sample.prev,
            current: sample.current,
            window_secs: sample.window_secs,
        })
    }
}

/// Wall-clock sampler for push-in performance, including playout counters.
#[derive(Debug, Clone)]
pub struct PushInPerfSampler {
    baseline: Option<RealtimeStreamCounters>,
    last_sample_at: Option<Instant>,
    interval: Duration,
}

impl Default for PushInPerfSampler {
    fn default() -> Self {
        Self::new(DEFAULT_SAMPLE_INTERVAL)
    }
}

impl PushInPerfSampler {
    pub fn new(interval: Duration) -> Self {
        Self {
            baseline: None,
            last_sample_at: None,
            interval,
        }
    }

    /// Sampler with [`TUNING_SAMPLE_INTERVAL`].
    pub fn for_tuning() -> Self {
        Self::new(TUNING_SAMPLE_INTERVAL)
    }

    pub fn reset(&mut self) {
        *self = Self::new(self.interval);
    }

    pub fn maybe_sample(
        &mut self,
        current: RealtimeStreamCounters,
        now: Instant,
    ) -> Option<PushInPerfSample> {
        if let Some(prev) = self.baseline {
            if stream_decreased(current, prev) {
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
        Some(PushInPerfSample {
            rates: push_in_perf_rates_from_delta(prev, current, window_secs),
            prev,
            current,
            window_secs,
        })
    }
}

/// Structured log fields for a push-out performance sample.
pub fn format_push_out_perf_detail(rates: &PushOutPerfRates) -> String {
    format!(
        "packets_built_per_min={:.1} skipped_per_min={:.1} over_budget_per_min={:.1} displaced_per_min={:.1} stress={} focus={}",
        rates.packets_built_per_min,
        rates.skipped_per_min,
        rates.over_budget_per_min,
        rates.displaced_per_min,
        rates.carriage.stress.as_str(),
        rates.focus.as_str(),
    )
}

/// Structured log fields for a push-in performance sample.
pub fn format_push_in_perf_detail(rates: &PushInPerfRates) -> String {
    let latency = rates
        .playout_latency
        .map(|v| format!("{v:.4}"))
        .unwrap_or_else(|| "none".to_string());
    format!(
        "packets_opened_per_min={:.1} packets_played_per_min={:.1} dropped_packets_per_min={:.1} skipped_frames_per_min={:.1} held={} latency={} stress={} focus={}",
        rates.packets_opened_per_min,
        rates.packets_played_per_min,
        rates.dropped_packets_per_min,
        rates.skipped_frames_per_min,
        rates.held,
        latency,
        rates.carriage.stress.as_str(),
        rates.focus.as_str(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::carriage::InboundCarriageCounters;

    #[test]
    fn push_out_idle_when_no_packets_built() {
        assert_eq!(
            classify_push_out_focus(0, 0, 0, 0, CarriageStress::Normal),
            FlowPerfFocus::Idle
        );
    }

    #[test]
    fn push_out_replay_pressure_when_stress_busy() {
        assert_eq!(
            classify_push_out_focus(100, 0, 0, 0, CarriageStress::Busy),
            FlowPerfFocus::ReplayPressure
        );
    }

    #[test]
    fn push_out_local_backpressure_when_skipped() {
        assert_eq!(
            classify_push_out_focus(100, 2, 0, 0, CarriageStress::Normal),
            FlowPerfFocus::LocalBackpressure
        );
    }

    #[test]
    fn push_out_healthy_when_moving_and_quiet() {
        assert_eq!(
            classify_push_out_focus(100, 0, 0, 0, CarriageStress::Normal),
            FlowPerfFocus::Healthy
        );
    }

    #[test]
    fn push_in_playout_drops_when_dropped_packets() {
        assert_eq!(
            classify_push_in_focus(50, 3, 0, CarriageStress::Normal),
            FlowPerfFocus::PlayoutDrops
        );
    }

    #[test]
    fn push_out_rates_include_throughput() {
        let prev = ReplayCounters::default();
        let current = ReplayCounters {
            packets_built: 120,
            retransmit_requests: 0,
            ..Default::default()
        };
        let rates = push_out_perf_rates_from_delta(prev, current, 60.0);
        assert!((rates.packets_built_per_min - 120.0).abs() < 0.01);
        assert_eq!(rates.focus, FlowPerfFocus::Healthy);
    }

    #[test]
    fn push_out_tuning_sampler_emits_after_five_seconds() {
        let mut sampler = PushOutPerfSampler::for_tuning();
        let t0 = Instant::now();
        assert!(sampler
            .maybe_sample(ReplayCounters::default(), t0)
            .is_none());
        let sample = sampler
            .maybe_sample(
                ReplayCounters {
                    packets_built: 40,
                    ..Default::default()
                },
                t0 + TUNING_SAMPLE_INTERVAL,
            )
            .expect("tuning window");
        assert!((sample.rates.packets_built_per_min - 480.0).abs() < 0.01);
        assert_eq!(sample.rates.focus, FlowPerfFocus::Healthy);
        assert!(format_push_out_perf_detail(&sample.rates).contains("focus=healthy"));
    }

    #[test]
    fn push_out_sampler_reset_on_counter_drop() {
        let mut sampler = PushOutPerfSampler::for_tuning();
        let t0 = Instant::now();
        sampler.maybe_sample(
            ReplayCounters {
                packets_built: 10,
                ..Default::default()
            },
            t0,
        );
        assert!(sampler
            .maybe_sample(ReplayCounters::default(), t0 + Duration::from_secs(10))
            .is_none());
    }

    #[test]
    fn push_in_tuning_sampler_reports_playout_drops() {
        let mut sampler = PushInPerfSampler::for_tuning();
        let t0 = Instant::now();
        assert!(sampler
            .maybe_sample(RealtimeStreamCounters::default(), t0)
            .is_none());
        let current = RealtimeStreamCounters {
            receive: InboundCarriageCounters {
                packets_opened: 50,
                packets_played: 47,
                ..Default::default()
            },
            playout: PlayoutCounters {
                dropped_packets: 3,
                latency: Some(0.12),
                ..Default::default()
            },
            held: 2,
        };
        let sample = sampler
            .maybe_sample(current, t0 + TUNING_SAMPLE_INTERVAL)
            .expect("tuning window");
        assert_eq!(sample.rates.focus, FlowPerfFocus::PlayoutDrops);
        assert_eq!(sample.rates.held, 2);
        assert_eq!(sample.rates.playout_latency, Some(0.12));
        let detail = format_push_in_perf_detail(&sample.rates);
        assert!(detail.contains("focus=playout_drops"));
        assert!(detail.contains("latency=0.1200"));
    }

    #[test]
    fn push_out_perf_sample_diagnostic_when_replay_pressure() {
        let prev = ReplayCounters::default();
        let current = ReplayCounters {
            retransmit_requests: 20,
            packets_built: 100,
            ..Default::default()
        };
        let rates = push_out_perf_rates_from_delta(prev, current, 60.0);
        let sample = PushOutPerfSample {
            rates,
            prev,
            current,
            window_secs: 60.0,
        };
        assert_eq!(sample.rates.focus, FlowPerfFocus::ReplayPressure);
        assert!(sample
            .diagnostic_detail()
            .expect("diag")
            .contains("packets_built_per_min="));
    }

    #[test]
    fn push_out_health_reporter_matches_win2ap_network_stats_shape() {
        let mut reporter = PushOutHealthReporter::new();
        let t0 = Instant::now();
        assert!(reporter
            .maybe_sample(ReplayCounters::default(), t0)
            .is_none());
        let sample = reporter
            .maybe_sample(
                ReplayCounters {
                    retransmit_requests: 16,
                    ..Default::default()
                },
                t0 + Duration::from_secs(60),
            )
            .expect("health window");
        assert_eq!(sample.rates.stress, CarriageStress::Busy);
        assert!(PushOutHealthReporter::format_framing_detail(&sample).contains("stress=busy"));
        assert!(sample
            .diagnostic_detail
            .as_ref()
            .expect("diag")
            .contains("sync_per_min="));
    }

    #[test]
    fn push_out_health_normal_has_no_diagnostic() {
        let sample = PushOutHealthSample {
            rates: PushCarriageRates {
                replay_req_per_min: 1.0,
                unavailable_per_min: 0.0,
                retransmitted_per_min: 0.0,
                over_budget_per_min: 0.0,
                stress: CarriageStress::Normal,
            },
            diagnostic_detail: None,
            window_secs: 60.0,
        };
        assert!(sample.diagnostic_detail.is_none());
    }

    #[test]
    fn push_in_health_reporter_emits_diagnostic_when_busy() {
        let mut reporter = PushInHealthReporter::new();
        let t0 = Instant::now();
        assert!(reporter
            .maybe_sample(InboundCarriageCounters::default(), t0)
            .is_none());
        let sample = reporter
            .maybe_sample(
                InboundCarriageCounters {
                    gaps_detected: 16,
                    ..Default::default()
                },
                t0 + Duration::from_secs(60),
            )
            .expect("health window");
        assert_eq!(sample.rates.stress, CarriageStress::Busy);
        assert!(PushInHealthReporter::format_framing_detail(&sample).contains("stress=busy"));
        assert!(sample
            .diagnostic_detail
            .as_ref()
            .expect("diag")
            .contains("packets_opened_per_min="));
    }

    #[test]
    fn push_in_sampler_rebaselines_when_playout_resets() {
        let mut sampler = PushInPerfSampler::for_tuning();
        let t0 = Instant::now();
        sampler.maybe_sample(
            RealtimeStreamCounters {
                playout: PlayoutCounters {
                    dropped_packets: 4,
                    ..Default::default()
                },
                ..Default::default()
            },
            t0,
        );
        assert!(sampler
            .maybe_sample(RealtimeStreamCounters::default(), t0 + Duration::from_secs(10))
            .is_none());
    }
}
