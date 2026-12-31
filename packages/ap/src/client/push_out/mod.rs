//! Client **push out**: this product starts the session and sends audio.
//!
//! Tune this path with [`PushOutPerfSampler::for_tuning`].

mod diagnosis;

pub use diagnosis::{
    classify, diagnosis_detail, DiagnosisClass, PipelineSnapshot,
};
pub use crate::rtp::{
    format_push_out_perf_detail, FlowPerfFocus, PushOutHealthReporter, PushOutHealthSample,
    PushOutPerfSampler, PushRealtime, PushReplaySource, RealtimeAction, ReplayCounters,
    TUNING_SAMPLE_INTERVAL,
};
pub use crate::rtsp::{RtspError, SessionControl};
pub use kernel::{direction_name, Initiation, Transmission};

/// Blueprint direction slug for this transfer.
pub fn direction_id() -> &'static str {
    "audio_push_out"
}

pub fn transmission() -> Transmission {
    Transmission::Outbound
}

pub fn initiation() -> Initiation {
    Initiation::Push
}

pub fn direction_slug() -> &'static str {
    direction_name(transmission(), initiation())
}

/// Initiate RTSP session access for client push out.
pub fn setup_session(session: &mut impl SessionControl) -> Result<(), RtspError> {
    session.setup(transmission(), initiation())
}
