//! Retry and wait delays for service recovery. `retry_after` wins; otherwise the delay grows by attempt up to a cap.

use std::time::Duration;

/// Delay schedule for retry and wait recovery.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Backoff {
    pub initial: Duration,
    pub cap: Duration,
}

impl Backoff {
    pub const fn new(initial: Duration, cap: Duration) -> Self {
        Self { initial, cap }
    }

    pub const fn constant(delay: Duration) -> Self {
        Self {
            initial: delay,
            cap: delay,
        }
    }

    /// Attempt is 1-based. Attempt 1 returns `initial`.
    pub fn delay(self, attempt: u32, retry_after: Option<Duration>) -> Duration {
        if let Some(delay) = retry_after {
            return delay;
        }
        let shift = attempt.saturating_sub(1).min(16);
        let grown = self.initial.saturating_mul(1u32 << shift);
        grown.min(self.cap)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retry_after_wins_over_growth() {
        let backoff = Backoff::new(Duration::from_millis(200), Duration::from_secs(8));
        assert_eq!(
            backoff.delay(3, Some(Duration::from_secs(2))),
            Duration::from_secs(2)
        );
    }

    #[test]
    fn delay_grows_by_attempt_until_cap() {
        let backoff = Backoff::new(Duration::from_millis(200), Duration::from_millis(500));
        assert_eq!(backoff.delay(1, None), Duration::from_millis(200));
        assert_eq!(backoff.delay(2, None), Duration::from_millis(400));
        assert_eq!(backoff.delay(3, None), Duration::from_millis(500));
    }
}
