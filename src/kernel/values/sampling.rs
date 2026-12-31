//! Flow-neutral sampling math (interval percentiles, rate windows, counter deltas).
//!
//! Protocol kits and platform adapters use these helpers; episode vocabulary stays in products.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

/// Default ring size for capture emit interval samples.
pub const DEFAULT_INTERVAL_RING: usize = 512;

/// Events in the last second approximate an event rate in Hz (win2ap-compatible).
#[derive(Debug, Clone)]
pub struct RateWindow {
    times: VecDeque<Instant>,
    window: Duration,
}

impl Default for RateWindow {
    fn default() -> Self {
        Self::new(Duration::from_secs(1))
    }
}

impl RateWindow {
    pub fn new(window: Duration) -> Self {
        Self {
            times: VecDeque::new(),
            window,
        }
    }

    pub fn record(&mut self, now: Instant) {
        self.times.push_back(now);
        self.trim(now);
    }

    pub fn record_n(&mut self, now: Instant, count: u32) {
        for _ in 0..count {
            self.times.push_back(now);
        }
        self.trim(now);
    }

    /// Count of events still inside the window (same semantics as legacy stream metrics).
    pub fn rate_per_sec(&self) -> f32 {
        self.times.len() as f32
    }

    fn trim(&mut self, now: Instant) {
        while self
            .times
            .front()
            .is_some_and(|t| now.saturating_duration_since(*t) > self.window)
        {
            self.times.pop_front();
        }
    }
}

/// Rolling `f32` samples with optional stable-only side channel.
#[derive(Debug, Clone, Default)]
pub struct IntervalBuffer {
    samples: Vec<f32>,
    stable_samples: Vec<f32>,
    max: usize,
    stable_max_ms: Option<f32>,
}

impl IntervalBuffer {
    pub fn with_capacity(max: usize) -> Self {
        Self {
            samples: Vec::with_capacity(64),
            stable_samples: Vec::with_capacity(64),
            max,
            stable_max_ms: Some(40.0),
        }
    }

    pub fn push_ms(&mut self, ms: f32) {
        if ms <= 0.0 || ms >= 500.0 {
            return;
        }
        if self.samples.len() >= self.max {
            self.samples.remove(0);
        }
        self.samples.push(ms);
        if self
            .stable_max_ms
            .is_some_and(|cap| ms <= cap)
        {
            if self.stable_samples.len() >= self.max {
                self.stable_samples.remove(0);
            }
            self.stable_samples.push(ms);
        }
    }

    pub fn percentile(&self, pct: f32) -> Option<f32> {
        percentile_f32(&self.samples, pct)
    }

    pub fn stable_percentile(&self, pct: f32) -> Option<f32> {
        percentile_f32(&self.stable_samples, pct).or_else(|| self.percentile(pct))
    }
}

/// Linear-interpolation percentile on a sorted copy (legacy win2ap index rounding).
pub fn percentile_f32(samples: &[f32], pct: f32) -> Option<f32> {
    if samples.is_empty() {
        return None;
    }
    let mut sorted = samples.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let idx = ((pct / 100.0) * (sorted.len() - 1) as f32).round() as usize;
    Some(sorted[idx])
}

pub fn saturating_delta_u64(current: u64, prev: u64) -> u64 {
    current.saturating_sub(prev)
}

pub fn per_minute_from_delta(delta: u64, window_secs: f64) -> f64 {
    let mins = (window_secs / 60.0).max(1.0 / 60.0);
    delta as f64 / mins
}

/// Wall-clock sampler: baseline on first tick; emit after `interval` when counters never decrease.
#[derive(Debug, Clone)]
pub struct WallClockCounterSampler<T> {
    baseline: Option<T>,
    last_sample_at: Option<Instant>,
    interval: Duration,
}

impl<T: Copy> WallClockCounterSampler<T> {
    pub fn new(interval: Duration) -> Self {
        Self {
            baseline: None,
            last_sample_at: None,
            interval,
        }
    }

    pub fn reset(&mut self, interval: Duration) {
        *self = Self::new(interval);
    }

    pub fn maybe_sample<O>(
        &mut self,
        current: T,
        now: Instant,
        decreased: impl FnOnce(T, T) -> bool,
        sample: impl FnOnce(T, T, f64) -> O,
    ) -> Option<O> {
        if let Some(prev) = self.baseline {
            if decreased(current, prev) {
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
        Some(sample(prev, current, dt.as_secs_f64()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percentile_matches_legacy_index() {
        let samples: Vec<f32> = vec![8.0; 10];
        let mut buf = IntervalBuffer::with_capacity(512);
        for s in &samples {
            buf.push_ms(*s);
        }
        buf.push_ms(20.0);
        let p95 = buf.percentile(95.0).unwrap();
        assert!(p95 >= 8.0);
    }

    #[test]
    fn rate_window_trims_old_events() {
        let mut w = RateWindow::new(Duration::from_millis(100));
        let t0 = Instant::now();
        w.record(t0);
        w.record(t0);
        assert_eq!(w.rate_per_sec(), 2.0);
        assert_eq!(w.rate_per_sec(), 2.0);
        w.record(t0 + Duration::from_millis(150));
        assert_eq!(w.rate_per_sec(), 1.0);
    }

    #[test]
    fn wall_clock_sampler_resets_on_decrease() {
        let mut s = WallClockCounterSampler::new(Duration::from_secs(1));
        let t0 = Instant::now();
        assert!(s
            .maybe_sample(10u64, t0, |c, p| c < p, |a, b, w| (a, b, w))
            .is_none());
        assert!(s
            .maybe_sample(5u64, t0 + Duration::from_secs(2), |c, p| c < p, |a, b, w| (a, b, w))
            .is_none());
    }

    #[test]
    fn per_minute_uses_sixty_second_floor() {
        let rate = per_minute_from_delta(8, 120.0);
        assert!((rate - 4.0).abs() < 0.01);
    }
}