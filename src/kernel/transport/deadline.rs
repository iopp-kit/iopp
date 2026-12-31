//! Transport time budget (sans-I/O). Kits wrap with named timeout slots; callers supply elapsed time.

use std::time::Duration;

/// A sans-io time budget. Callers supply elapsed time; core does not read a clock.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Deadline {
    pub budget: Duration,
}

impl Deadline {
    pub const fn new(budget: Duration) -> Self {
        Self { budget }
    }

    pub fn remaining(self, elapsed: Duration) -> Duration {
        self.budget.saturating_sub(elapsed)
    }

    pub fn expired(self, elapsed: Duration) -> bool {
        elapsed >= self.budget
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remaining_and_expired_follow_elapsed() {
        let deadline = Deadline::new(Duration::from_secs(10));
        assert_eq!(
            deadline.remaining(Duration::from_secs(3)),
            Duration::from_secs(7)
        );
        assert!(!deadline.expired(Duration::from_secs(9)));
        assert!(deadline.expired(Duration::from_secs(10)));
    }
}
