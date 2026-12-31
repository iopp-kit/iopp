//! Client **push in**: peer-initiated commands and events on a client session.
//!
//! Siri Remote pause arriving at win2ap is this direction. The PC stays the
//! AirPlay client.

pub use crate::rtsp::{RtspError, SessionControl};
pub use kernel::{direction_name, Initiation, Transmission};

/// Blueprint direction slug for this transfer.
pub fn direction_id() -> &'static str {
    "commands_push_in"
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

/// Accept RTSP session access for client push-in commands.
pub fn setup_session(session: &mut impl SessionControl) -> Result<(), RtspError> {
    session.setup(transmission(), initiation())
}
