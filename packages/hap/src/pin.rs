//! Receiver PIN policy constants and outcomes.

use std::net::{IpAddr, Ipv4Addr};
use std::time::Duration;

use kernel::{Backoff, ErrorKind};

pub const PIN_DIGITS: usize = 6;
pub const LEGACY_PIN_DIGITS: usize = 4;
pub const PIN_LIFETIME: Duration = Duration::from_secs(5 * 60);
pub const FREE_FAILURES: u32 = 3;
pub const BACKOFF_BASE: Duration = Duration::from_secs(2);
pub const BACKOFF_MAX: Duration = Duration::from_secs(5 * 60);
pub const MAX_FAILURES: u32 = 10;
pub const LOCKOUT: Duration = Duration::from_secs(60 * 60);
pub const LOCKOUT_MAX: Duration = Duration::from_secs(24 * 60 * 60);
pub const GLOBAL_MAX_FAILURES: usize = 50;
pub const GLOBAL_WINDOW: Duration = Duration::from_secs(60 * 60);
pub const MAX_TRACKED_SOURCES: usize = 256;
pub const SETUP_IN_FLIGHT_TIMEOUT: Duration = Duration::from_secs(5);
pub const PROMPT_MIN_INTERVAL: Duration = Duration::from_secs(5);

pub const ERROR_AUTHENTICATION: u8 = 0x02;
pub const ERROR_BACKOFF: u8 = 0x03;
pub const ERROR_MAX_TRIES: u8 = 0x05;
pub const ERROR_BUSY: u8 = 0x07;

pub const UNKNOWN_SOURCE: IpAddr = IpAddr::V4(Ipv4Addr::UNSPECIFIED);

/// IPv4-mapped IPv6 as IPv4; other IPv6 by /64.
pub fn source_key(peer: IpAddr) -> IpAddr {
    match peer.to_canonical() {
        IpAddr::V6(v6) => {
            let mut octets = v6.octets();
            octets[8..].fill(0);
            IpAddr::V6(octets.into())
        }
        v4 => v4,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PinPolicy {
    pin_for_pairing: bool,
    pin_for_every_session: bool,
    one_time_pairing: bool,
}

impl PinPolicy {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_pin_for_pairing(mut self, required: bool) -> Self {
        self.pin_for_pairing = required;
        self
    }

    pub fn with_pin_for_every_session(mut self, required: bool) -> Self {
        self.pin_for_every_session = required;
        self
    }

    pub fn with_one_time_pairing(mut self, required: bool) -> Self {
        self.one_time_pairing = required;
        self
    }

    pub fn pin_for_pairing(self) -> bool {
        self.pin_for_pairing
    }

    pub fn pin_for_every_session(self) -> bool {
        self.pin_for_every_session
    }

    pub fn one_time_pairing(self) -> bool {
        self.one_time_pairing
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PinRefusal {
    Backoff { retry_after: Duration },
    MaxTries,
    Busy,
}

impl PinRefusal {
    pub fn code(self) -> u8 {
        match self {
            Self::Backoff { .. } => ERROR_BACKOFF,
            Self::MaxTries => ERROR_MAX_TRIES,
            Self::Busy => ERROR_BUSY,
        }
    }

    pub fn retry_delay_seconds(self) -> Option<u16> {
        match self {
            Self::Backoff { retry_after } => Some(
                u16::try_from(retry_after.as_millis().div_ceil(1000))
                    .unwrap_or(u16::MAX)
                    .max(1),
            ),
            _ => None,
        }
    }

    pub fn kind(self) -> ErrorKind {
        match self {
            Self::Backoff { .. } => ErrorKind::RateLimited,
            Self::MaxTries => ErrorKind::Locked,
            Self::Busy => ErrorKind::Busy,
        }
    }

    /// Concrete PIN backoff over the shared [`Backoff`] schedule.
    pub fn backoff(self) -> Option<Backoff> {
        match self {
            Self::Backoff { retry_after } => Some(Backoff::constant(retry_after)),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PinStart {
    Show(String),
    AlreadyShown,
    Refused(PinRefusal),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PinClaim {
    Claimed(String),
    Drawn(String),
    Refused(PinRefusal),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PinAfterFailure {
    Replaced(String),
    LockedOut,
    Counted,
    Unchanged,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PinNotice {
    Expired,
    Locked { for_duration: Duration },
    Unlocked,
}
