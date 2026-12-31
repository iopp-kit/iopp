//! Named sans-I/O time budgets for protocol kits.

use std::time::Duration;

use super::deadline::Deadline;

/// Kit-facing budget (wraps [`Deadline`] with shared defaults).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Budget {
    pub deadline: Deadline,
}

impl Budget {
    pub const fn new(budget: Duration) -> Self {
        Self {
            deadline: Deadline::new(budget),
        }
    }

    pub fn discovery_browse() -> Self {
        Self::new(Duration::from_millis(800))
    }

    pub fn ntp_follow() -> Self {
        Self::new(Duration::from_millis(50))
    }

    pub fn rtp_recv() -> Self {
        Self::new(Duration::from_millis(200))
    }

    pub fn remaining(self, elapsed: Duration) -> Duration {
        self.deadline.remaining(elapsed)
    }

    pub fn expired(self, elapsed: Duration) -> bool {
        self.deadline.expired(elapsed)
    }
}

impl Default for Budget {
    fn default() -> Self {
        Self::discovery_browse()
    }
}