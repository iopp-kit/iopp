//! Host **push in**: this product accepts AirPlay audio as the LAN target.

pub use crate::rtp::{
    format_push_in_perf_detail, InboundCarriageCounters, PushInHealthReporter,
    PushInHealthSample, PushInPerfSampler, RealtimeStreamCounters, ReceiveBuffered,
    ReceiveRealtime, TUNING_SAMPLE_INTERVAL,
};
pub use crate::rtsp::{RtspError, SessionControl};
pub use kernel::{direction_name, Initiation, Transmission};

/// Blueprint direction slug for this transfer.
pub fn direction_id() -> &'static str {
    "audio_push_in"
}

pub fn transmission() -> Transmission {
    Transmission::Inbound
}

pub fn initiation() -> Initiation {
    Initiation::Push
}

pub fn direction_slug() -> &'static str {
    direction_name(transmission(), initiation())
}

/// Accept RTSP session access for host push-in audio.
pub fn setup_session(session: &mut impl SessionControl) -> Result<(), RtspError> {
    session.setup(transmission(), initiation())
}
