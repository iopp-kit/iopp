//! Platform capture pipeline metrics (portable subset of win2ap `StreamMetrics`).

use std::time::{Duration, Instant};

use kernel::{IntervalBuffer, RateWindow, DEFAULT_INTERVAL_RING};

use crate::{PCM_FRAME_SAMPLES, SAMPLE_RATE};

/// Nominal stereo PCM frames per second at the kit frame size.
pub const NOMINAL_CAPTURE_FPS: f32 = SAMPLE_RATE as f32 / (PCM_FRAME_SAMPLES as f32 / 2.0);

const CAPTURE_HEARTBEAT_DEAD_MS: u64 = 500;
const EMIT_STALL_MS: u64 = 150;

/// Rolling capture-side telemetry for push-out pipelines.
#[derive(Debug)]
pub struct CapturePipelineMetrics {
    intervals: IntervalBuffer,
    last_capture_emit: Option<Instant>,
    last_real_pcm: Option<Instant>,
    last_capture_heartbeat: Option<Instant>,
    capture_emit_rate: RateWindow,
    sender_pull_rate: RateWindow,
    stash_sum_frames: u64,
    stash_samples: u64,
    stash_min_frames: u32,
    stash_min_initialized: bool,
    underrun_full: u32,
    underrun_low: u32,
    capture_idle: u32,
    pcm_queue_depth: u32,
    pcm_queue_depth_max: u32,
    capture_frames_emitted: u64,
    silence_pads: u64,
    wasapi_packets: u64,
    dropped_frames: u64,
    sender_pulls: u64,
    resampler_pending: u32,
    playout_hold: bool,
    capture_thread_alive: bool,
}

impl Default for CapturePipelineMetrics {
    fn default() -> Self {
        Self {
            intervals: IntervalBuffer::with_capacity(DEFAULT_INTERVAL_RING),
            last_capture_emit: None,
            last_real_pcm: None,
            last_capture_heartbeat: None,
            capture_emit_rate: RateWindow::default(),
            sender_pull_rate: RateWindow::default(),
            stash_sum_frames: 0,
            stash_samples: 0,
            stash_min_frames: u32::MAX,
            stash_min_initialized: false,
            underrun_full: 0,
            underrun_low: 0,
            capture_idle: 0,
            pcm_queue_depth: 0,
            pcm_queue_depth_max: 0,
            capture_frames_emitted: 0,
            silence_pads: 0,
            wasapi_packets: 0,
            dropped_frames: 0,
            sender_pulls: 0,
            resampler_pending: 0,
            playout_hold: false,
            capture_thread_alive: false,
        }
    }
}

impl CapturePipelineMetrics {
    pub fn record_capture_heartbeat(&mut self) {
        self.last_capture_heartbeat = Some(Instant::now());
        self.capture_thread_alive = true;
    }

    pub fn set_capture_thread_alive(&mut self, alive: bool) {
        self.capture_thread_alive = alive;
        if alive {
            self.last_capture_heartbeat = Some(Instant::now());
        }
    }

    pub fn record_wasapi_packet(&mut self) {
        self.wasapi_packets = self.wasapi_packets.saturating_add(1);
    }

    pub fn record_resampler_pending(&mut self, pending: u32) {
        self.resampler_pending = pending;
    }

    pub fn record_dropped_frames(&mut self, total: u64) {
        self.dropped_frames = total;
    }

    pub fn record_capture_frame_emitted(&mut self) {
        self.record_capture_emit(false);
    }

    pub fn record_silence_pad(&mut self) {
        self.silence_pads = self.silence_pads.saturating_add(1);
        self.record_capture_emit(true);
    }

    fn record_capture_emit(&mut self, silence: bool) {
        let now = Instant::now();
        if !silence {
            self.capture_frames_emitted = self.capture_frames_emitted.saturating_add(1);
            self.last_real_pcm = Some(now);
        }
        if let Some(prev) = self.last_capture_emit {
            let ms = now.duration_since(prev).as_secs_f32() * 1000.0;
            self.intervals.push_ms(ms);
        }
        self.last_capture_emit = Some(now);
        self.capture_emit_rate.record(now);
        self.record_capture_heartbeat();
    }

    pub fn record_sender_pull(&mut self, frames: u32) {
        if frames == 0 {
            return;
        }
        let now = Instant::now();
        self.sender_pulls = self.sender_pulls.saturating_add(frames as u64);
        self.sender_pull_rate.record_n(now, frames);
    }

    pub fn record_stash_frames(&mut self, frames: u32) {
        self.stash_sum_frames += frames as u64;
        self.stash_samples += 1;
        if !self.stash_min_initialized {
            self.stash_min_frames = frames;
            self.stash_min_initialized = true;
        } else {
            self.stash_min_frames = self.stash_min_frames.min(frames);
        }
    }

    pub fn record_underrun_full(&mut self) {
        self.underrun_full += 1;
    }

    pub fn record_underrun_low(&mut self) {
        self.underrun_low += 1;
    }

    pub fn record_capture_idle(&mut self) {
        self.capture_idle += 1;
    }

    pub fn note_pcm_queue_depth(&mut self, depth: u32) {
        self.pcm_queue_depth = depth;
        self.pcm_queue_depth_max = self.pcm_queue_depth_max.max(depth);
    }

    pub fn set_playout_hold(&mut self, hold: bool) {
        self.playout_hold = hold;
    }

    pub fn capture_interval_p50_ms(&self) -> Option<f32> {
        self.intervals.percentile(50.0)
    }

    pub fn capture_interval_p95_ms(&self) -> Option<f32> {
        self.intervals.percentile(95.0)
    }

    pub fn capture_interval_p95_stable_ms(&self) -> Option<f32> {
        self.intervals.stable_percentile(95.0)
    }

    pub fn stash_avg_frames(&self) -> Option<f32> {
        if self.stash_samples == 0 {
            return None;
        }
        Some(self.stash_sum_frames as f32 / self.stash_samples as f32)
    }

    pub fn stash_min_frames(&self) -> Option<u32> {
        self.stash_min_initialized.then_some(self.stash_min_frames)
    }

    pub fn underrun_full_count(&self) -> u32 {
        self.underrun_full
    }

    pub fn underrun_low_count(&self) -> u32 {
        self.underrun_low
    }

    pub fn capture_idle_count(&self) -> u32 {
        self.capture_idle
    }

    pub fn capture_emit_fps(&self) -> f32 {
        self.capture_emit_rate.rate_per_sec()
    }

    pub fn sender_pull_fps(&self) -> f32 {
        self.sender_pull_rate.rate_per_sec()
    }

    pub fn ms_since_capture_emit(&self) -> Option<u64> {
        self.last_capture_emit
            .map(|t| t.elapsed().as_millis() as u64)
    }

    pub fn ms_since_real_pcm(&self) -> Option<u64> {
        self.last_real_pcm
            .map(|t| t.elapsed().as_millis() as u64)
    }

    pub fn pcm_queue_depth(&self) -> u32 {
        self.pcm_queue_depth
    }

    pub fn dropped_frames(&self) -> u64 {
        self.dropped_frames
    }

    pub fn silence_pads(&self) -> u64 {
        self.silence_pads
    }

    pub fn capture_frames_emitted(&self) -> u64 {
        self.capture_frames_emitted
    }

    pub fn playout_hold(&self) -> bool {
        self.playout_hold
    }

    pub fn capture_thread_alive(&self) -> bool {
        if !self.capture_thread_alive {
            return false;
        }
        self.last_capture_heartbeat
            .map(|t| t.elapsed() < Duration::from_millis(CAPTURE_HEARTBEAT_DEAD_MS))
            .unwrap_or(false)
    }

    pub fn capture_emit_healthy(&self) -> bool {
        if !self.capture_thread_alive() {
            return false;
        }
        if let Some(ms) = self.ms_since_capture_emit() {
            if ms > EMIT_STALL_MS {
                return false;
            }
        }
        self.capture_emit_fps() >= NOMINAL_CAPTURE_FPS * 0.7
    }

    pub fn calibration_detail(&self, extra_prebuffer: i32, jitter_margin: i32) -> String {
        let p50 = self
            .capture_interval_p50_ms()
            .map(|v| format!("{v:.1}"))
            .unwrap_or_else(|| "-".into());
        let p95 = self
            .capture_interval_p95_ms()
            .map(|v| format!("{v:.1}"))
            .unwrap_or_else(|| "-".into());
        format!(
            "capture_p50_ms={p50} capture_p95_ms={p95} extra_prebuffer={extra_prebuffer} jitter_margin={jitter_margin}"
        )
    }

    pub fn pulse_detail(&self, diagnosis_class: &str) -> String {
        let p95 = self
            .capture_interval_p95_ms()
            .map(|v| format!("{v:.1}"))
            .unwrap_or_else(|| "-".into());
        let stash_min = self
            .stash_min_frames()
            .map(|v| v.to_string())
            .unwrap_or_else(|| "-".into());
        format!(
            "capture_p95_ms={p95} stash_min={stash_min} emit_fps={:.0} pull_fps={:.0} queue={} drops={} pads={} alive={} hold={} class={}",
            self.capture_emit_fps(),
            self.sender_pull_fps(),
            self.pcm_queue_depth,
            self.dropped_frames,
            self.silence_pads,
            if self.capture_thread_alive() { 1 } else { 0 },
            if self.playout_hold { 1 } else { 0 },
            diagnosis_class,
        )
    }

    pub fn summary_metrics_suffix(&self, diagnosis_class: &str) -> String {
        let p95 = self
            .capture_interval_p95_stable_ms()
            .map(|v| format!("{v:.1}"))
            .unwrap_or_else(|| "-".into());
        format!(
            "metrics_capture_p95={p95} metrics_underrun_full={} metrics_underrun_low={} metrics_capture_idle={} metrics_stash_min={} metrics_diagnosis={}",
            self.underrun_full,
            self.underrun_low,
            self.capture_idle,
            self.stash_min_frames()
                .map(|v| v.to_string())
                .unwrap_or_else(|| "-".into()),
            diagnosis_class,
        )
    }

    pub fn jitter_margin_frames_from_capture(&self) -> i32 {
        self.jitter_margin_frames_from_capture_opts(false)
    }

    pub fn jitter_margin_frames_from_capture_opts(&self, virtual_cable_path: bool) -> i32 {
        let Some(p95) = self.capture_interval_p95_stable_ms() else {
            return 0;
        };
        let threshold = if virtual_cable_path { 8.0 } else { 9.5 };
        if p95 <= threshold {
            return 0;
        }
        ((p95 / 8.0).ceil() as i32).min(4)
    }

    pub fn session_healthy_for_calibration(
        &self,
        effective_target_stash_frames: u32,
        final_tier: u8,
    ) -> bool {
        final_tier == 0
            && self.underrun_full == 0
            && self.underrun_low < 5
            && self
                .stash_min_frames()
                .map(|m| m >= effective_target_stash_frames.saturating_sub(1))
                .unwrap_or(true)
    }
}

#[cfg(test)]
impl CapturePipelineMetrics {
    pub(crate) fn push_interval_ms_for_test(&mut self, ms: f32) {
        self.intervals.push_ms(ms);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn push_intervals(m: &mut CapturePipelineMetrics, values: &[f32]) {
        for &ms in values {
            m.push_interval_ms_for_test(ms);
        }
    }

    #[test]
    fn capture_interval_percentiles() {
        let mut m = CapturePipelineMetrics::default();
        push_intervals(&mut m, &[8.0; 10]);
        m.push_interval_ms_for_test(20.0);
        let p95 = m.capture_interval_p95_ms().unwrap();
        assert!(p95 >= 8.0);
    }

    #[test]
    fn jitter_margin_from_p95() {
        let mut m = CapturePipelineMetrics::default();
        push_intervals(&mut m, &[16.0; 5]);
        assert!(m.jitter_margin_frames_from_capture() >= 2);
    }

    #[test]
    fn session_health_flags_underrun() {
        let mut m = CapturePipelineMetrics::default();
        m.record_stash_frames(7);
        assert!(m.session_healthy_for_calibration(7, 0));
        m.record_underrun_full();
        assert!(!m.session_healthy_for_calibration(7, 0));
    }

    #[test]
    fn nominal_fps_matches_sample_rate() {
        let expected = SAMPLE_RATE as f32 / (PCM_FRAME_SAMPLES as f32 / 2.0);
        assert!((NOMINAL_CAPTURE_FPS - expected).abs() < 0.01);
    }
}