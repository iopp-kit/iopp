//! Shared value types used across layers.

pub mod sampling;

pub use sampling::{
    per_minute_from_delta, percentile_f32, saturating_delta_u64, IntervalBuffer, RateWindow,
    WallClockCounterSampler, DEFAULT_INTERVAL_RING,
};