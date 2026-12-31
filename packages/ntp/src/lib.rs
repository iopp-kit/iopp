//! NTP timing contracts.

use kernel::transport::Budget;

mod error;

pub use error::NtpError;

/// Default NTP follow poll window.
pub type FollowDeadline = Budget;

/// Seconds between the NTP epoch (1900-01-01) and the Unix epoch (1970-01-01).
pub const NTP_UNIX_OFFSET: u64 = 2_208_988_800;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct NtpTimestamp {
    pub seconds: u32,
    pub fraction: u32,
}

impl NtpTimestamp {
    pub fn from_unix(secs: u64, nanos: u32) -> Self {
        let ntp_secs = secs.saturating_add(NTP_UNIX_OFFSET);
        let fraction = ((u64::from(nanos) << 32) / 1_000_000_000) as u32;
        Self {
            seconds: ntp_secs as u32,
            fraction,
        }
    }
}

pub trait Clock {
    fn now(&self) -> NtpTimestamp;
}

pub trait Follow {
    fn observe(&mut self, remote: NtpTimestamp) -> Result<(), NtpError>;
    fn estimate(&self) -> Option<NtpTimestamp>;
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    struct Fixed(NtpTimestamp);

    impl Clock for Fixed {
        fn now(&self) -> NtpTimestamp {
            self.0
        }
    }

    #[test]
    fn clock_now_returns_stamp() {
        let clock = Fixed(NtpTimestamp {
            seconds: 1,
            fraction: 2,
        });
        assert_eq!(clock.now().seconds, 1);
    }

    #[test]
    fn from_unix_adds_ntp_epoch_offset() {
        let stamp = NtpTimestamp::from_unix(0, 0);
        assert_eq!(stamp.seconds, NTP_UNIX_OFFSET as u32);
        assert_eq!(stamp.fraction, 0);
    }

    #[test]
    fn default_follow_budget_is_50ms() {
        assert_eq!(
            Budget::ntp_follow().deadline.budget,
            Duration::from_millis(50)
        );
    }
}