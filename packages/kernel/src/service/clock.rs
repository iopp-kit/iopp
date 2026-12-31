//! Wall clock for leases, expiry, and outbox age (injectable in tests).

use std::time::{Duration, Instant, SystemTime};

/// Time source for store and interaction runners.
pub trait Clock {
    fn now(&self) -> SystemTime;
    fn instant(&self) -> Instant;
}

/// System clock for production wiring.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> SystemTime {
        SystemTime::now()
    }

    fn instant(&self) -> Instant {
        Instant::now()
    }
}

/// Fixed instant for deterministic tests.
#[derive(Debug, Clone)]
pub struct FixedClock {
    pub now: SystemTime,
    pub instant: Instant,
}

impl Clock for FixedClock {
    fn now(&self) -> SystemTime {
        self.now
    }

    fn instant(&self) -> Instant {
        self.instant
    }
}

impl FixedClock {
    pub fn advance(&mut self, duration: Duration) {
        self.now += duration;
        self.instant += duration;
    }
}