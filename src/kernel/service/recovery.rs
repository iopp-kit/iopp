//! Recovery protocol after classified failures. Products execute actions; the service layer sequences them.

use std::time::Duration;

use super::backoff::Backoff;
use crate::error::{ClassifiedError, Recovery};
use crate::failure::{classify_from_protocol_layer, Failure};
use crate::service::interaction::phase::Phase as InteractionPhase;
use crate::transport::deadline::Deadline;

/// Bounds and default delays for one recovery session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecoveryPolicy {
    pub max_attempts: u32,
    pub max_elapsed: Duration,
    pub retry_delay: Duration,
    pub wait_delay: Duration,
    pub delay_cap: Duration,
}

impl Default for RecoveryPolicy {
    fn default() -> Self {
        Self {
            max_attempts: 3,
            max_elapsed: Duration::from_secs(10),
            retry_delay: Duration::from_millis(200),
            wait_delay: Duration::from_secs(1),
            delay_cap: Duration::from_secs(8),
        }
    }
}

impl RecoveryPolicy {
    pub fn deadline(self) -> Deadline {
        Deadline::new(self.max_elapsed)
    }

    pub fn retry_backoff(self) -> Backoff {
        Backoff::new(self.retry_delay, self.delay_cap)
    }

    pub fn wait_backoff(self) -> Backoff {
        Backoff::new(self.wait_delay, self.delay_cap)
    }
}

/// Why the recovery protocol stopped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StopReason {
    Action,
    AttemptCap,
    BudgetExhausted,
    RetryAfterExceedsBudget,
    DelayExceedsBudget,
}

impl StopReason {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Action => "action",
            Self::AttemptCap => "attempt_cap",
            Self::BudgetExhausted => "budget_exhausted",
            Self::RetryAfterExceedsBudget => "retry_after_exceeds_budget",
            Self::DelayExceedsBudget => "delay_exceeds_budget",
        }
    }
}

/// One step the product must execute.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecoveryAction {
    Delay { duration: Duration },
    Retry,
    Authenticate,
    Pair,
    Rekey,
    Reset,
    FreeCapacity,
    FixInput,
    Stop { reason: StopReason },
    Recovered,
}

impl RecoveryAction {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Delay { .. } => "delay",
            Self::Retry => "retry",
            Self::Authenticate => "authenticate",
            Self::Pair => "pair",
            Self::Rekey => "rekey",
            Self::Reset => "reset",
            Self::FreeCapacity => "free_capacity",
            Self::FixInput => "fix_input",
            Self::Stop { .. } => "stop",
            Self::Recovered => "recovered",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    Idle,
    DelayThen(Recovery),
    Acting(Recovery),
    Stopped(StopReason),
    Recovered,
}

/// Sequences recovery for one operation. Callers supply elapsed time; core does not sleep.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecoveryMachine {
    policy: RecoveryPolicy,
    attempts: u32,
    phase: Phase,
}

impl RecoveryMachine {
    pub fn new(policy: RecoveryPolicy) -> Self {
        Self {
            policy,
            attempts: 0,
            phase: Phase::Idle,
        }
    }

    pub fn attempts(&self) -> u32 {
        self.attempts
    }

    /// Start a new recovery session with the same policy.
    pub fn reset(&mut self) {
        self.attempts = 0;
        self.phase = Phase::Idle;
    }

    /// The original operation failed. Consumes blueprint [`Failure::retry`].
    pub fn on_failure(
        &mut self,
        failure: &Failure,
        retry_after: Option<Duration>,
        elapsed: Duration,
    ) -> RecoveryAction {
        self.attempts = self.attempts.saturating_add(1);
        self.plan_recovery(failure.retry, retry_after, elapsed)
    }

    /// Classified failure path: builds a blueprint failure, then [`Self::on_failure`].
    pub fn on_classified_failure(
        &mut self,
        error: &ClassifiedError,
        elapsed: Duration,
    ) -> RecoveryAction {
        let sublayer = classify_from_protocol_layer(error.protocol.layer);
        let failure = Failure::from_classified(error, sublayer, InteractionPhase::Establishment);
        self.on_failure(&failure, error.retry_after, elapsed)
    }

    /// A delay finished. Returns the action that was waiting.
    pub fn on_delay_elapsed(&mut self) -> RecoveryAction {
        match self.phase {
            Phase::DelayThen(recovery) => {
                self.phase = Phase::Acting(recovery);
                action_for(recovery)
            }
            Phase::Stopped(reason) => RecoveryAction::Stop { reason },
            Phase::Recovered => RecoveryAction::Recovered,
            Phase::Idle | Phase::Acting(_) => RecoveryAction::Stop {
                reason: StopReason::Action,
            },
        }
    }

    /// Pair, rekey, authenticate, reset, free-capacity, or fix-input succeeded.
    pub fn on_action_ok(&mut self) -> RecoveryAction {
        match self.phase {
            Phase::Acting(recovery) => match recovery.follow_up() {
                Some(Recovery::Retry) => {
                    self.phase = Phase::Acting(Recovery::Retry);
                    RecoveryAction::Retry
                }
                Some(next) => {
                    self.phase = Phase::Acting(next);
                    action_for(next)
                }
                None => RecoveryAction::Stop {
                    reason: StopReason::Action,
                },
            },
            Phase::Stopped(reason) => RecoveryAction::Stop { reason },
            Phase::Recovered => RecoveryAction::Recovered,
            Phase::Idle | Phase::DelayThen(_) => RecoveryAction::Stop {
                reason: StopReason::Action,
            },
        }
    }

    /// A recovery action failed with a new classified error.
    pub fn on_action_failed(
        &mut self,
        error: &ClassifiedError,
        elapsed: Duration,
    ) -> RecoveryAction {
        self.on_classified_failure(error, elapsed)
    }

    /// The original operation succeeded after recovery.
    pub fn on_success(&mut self) -> RecoveryAction {
        self.phase = Phase::Recovered;
        RecoveryAction::Recovered
    }

    fn plan_recovery(
        &mut self,
        recovery: Recovery,
        retry_after: Option<Duration>,
        elapsed: Duration,
    ) -> RecoveryAction {
        let deadline = self.policy.deadline();
        if deadline.expired(elapsed) {
            return self.stop(StopReason::BudgetExhausted);
        }
        if self.attempts >= self.policy.max_attempts {
            return self.stop(StopReason::AttemptCap);
        }

        if recovery == Recovery::Stop {
            return self.stop(StopReason::Action);
        }

        if matches!(recovery, Recovery::Retry | Recovery::Wait) {
            let delay = delay_for(recovery, retry_after, self.attempts, &self.policy);
            let remaining = deadline.remaining(elapsed);
            if delay > remaining {
                let reason = if retry_after.is_some() {
                    StopReason::RetryAfterExceedsBudget
                } else {
                    StopReason::DelayExceedsBudget
                };
                return self.stop(reason);
            }
            if delay.is_zero() {
                self.phase = Phase::Acting(Recovery::Retry);
                return RecoveryAction::Retry;
            }
            self.phase = Phase::DelayThen(Recovery::Retry);
            return RecoveryAction::Delay { duration: delay };
        }

        self.phase = Phase::Acting(recovery);
        action_for(recovery)
    }

    fn stop(&mut self, reason: StopReason) -> RecoveryAction {
        self.phase = Phase::Stopped(reason);
        RecoveryAction::Stop { reason }
    }
}

fn delay_for(
    recovery: Recovery,
    retry_after: Option<Duration>,
    attempt: u32,
    policy: &RecoveryPolicy,
) -> Duration {
    let backoff = match recovery {
        Recovery::Wait => policy.wait_backoff(),
        _ => policy.retry_backoff(),
    };
    backoff.delay(attempt, retry_after)
}

fn action_for(recovery: Recovery) -> RecoveryAction {
    match recovery {
        Recovery::Retry => RecoveryAction::Retry,
        Recovery::Wait => RecoveryAction::Retry,
        Recovery::Authenticate => RecoveryAction::Authenticate,
        Recovery::Pair => RecoveryAction::Pair,
        Recovery::Rekey => RecoveryAction::Rekey,
        Recovery::Reset => RecoveryAction::Reset,
        Recovery::FreeCapacity => RecoveryAction::FreeCapacity,
        Recovery::FixInput => RecoveryAction::FixInput,
        Recovery::Stop => RecoveryAction::Stop {
            reason: StopReason::Action,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::ErrorKind;
    use crate::transport::protocol::Protocol;

    use crate::failure::{FailureKind, Sublayer};
    use crate::Phase;

    fn error(kind: ErrorKind) -> ClassifiedError {
        ClassifiedError::new(Protocol::HAP, kind, "failed")
    }

    fn failure_from(kind: ErrorKind, retry: Recovery) -> Failure {
        Failure {
            sublayer: Sublayer::Security,
            phase: Phase::Establishment,
            kind: FailureKind::from_error_kind(kind),
            retry,
            outcome_known: Some(true),
            message: "failed".into(),
        }
    }

    #[test]
    fn timeout_delays_then_retries() {
        let mut machine = RecoveryMachine::new(RecoveryPolicy::default());
        assert_eq!(
            machine.on_classified_failure(&error(ErrorKind::Timeout), Duration::ZERO),
            RecoveryAction::Delay {
                duration: Duration::from_millis(200)
            }
        );
        assert_eq!(machine.on_delay_elapsed(), RecoveryAction::Retry);
        assert_eq!(machine.on_success(), RecoveryAction::Recovered);
    }

    #[test]
    fn wait_honors_retry_after() {
        let mut machine = RecoveryMachine::new(RecoveryPolicy::default());
        let busy = error(ErrorKind::Busy).with_retry_after(Duration::from_secs(3));
        assert_eq!(
            machine.on_classified_failure(&busy, Duration::ZERO),
            RecoveryAction::Delay {
                duration: Duration::from_secs(3)
            }
        );
        assert_eq!(machine.on_delay_elapsed(), RecoveryAction::Retry);
    }

    #[test]
    fn unpaired_pairs_then_retries() {
        let mut machine = RecoveryMachine::new(RecoveryPolicy::default());
        assert_eq!(
            machine.on_classified_failure(&error(ErrorKind::Unpaired), Duration::ZERO),
            RecoveryAction::Pair
        );
        assert_eq!(machine.on_action_ok(), RecoveryAction::Retry);
        assert_eq!(machine.on_success(), RecoveryAction::Recovered);
    }

    #[test]
    fn integrity_rekeys_then_retries() {
        let mut machine = RecoveryMachine::new(RecoveryPolicy::default());
        assert_eq!(
            machine.on_classified_failure(
                &ClassifiedError::new(Protocol::RTP, ErrorKind::Integrity, "open failed"),
                Duration::ZERO
            ),
            RecoveryAction::Rekey
        );
        assert_eq!(machine.on_action_ok(), RecoveryAction::Retry);
    }

    #[test]
    fn permanent_stops_immediately() {
        let mut machine = RecoveryMachine::new(RecoveryPolicy::default());
        assert_eq!(
            machine.on_classified_failure(&error(ErrorKind::Permanent), Duration::ZERO),
            RecoveryAction::Stop {
                reason: StopReason::Action
            }
        );
    }

    #[test]
    fn attempt_cap_stops_further_retry() {
        let policy = RecoveryPolicy {
            max_attempts: 2,
            ..RecoveryPolicy::default()
        };
        let mut machine = RecoveryMachine::new(policy);
        machine.on_classified_failure(&error(ErrorKind::Timeout), Duration::ZERO);
        machine.on_delay_elapsed();
        assert_eq!(
            machine.on_classified_failure(&error(ErrorKind::Timeout), Duration::from_millis(200)),
            RecoveryAction::Stop {
                reason: StopReason::AttemptCap
            }
        );
    }

    #[test]
    fn retry_after_beyond_budget_stops() {
        let mut machine = RecoveryMachine::new(RecoveryPolicy::default());
        let limited = error(ErrorKind::RateLimited).with_retry_after(Duration::from_secs(30));
        assert_eq!(
            machine.on_classified_failure(&limited, Duration::ZERO),
            RecoveryAction::Stop {
                reason: StopReason::RetryAfterExceedsBudget
            }
        );
    }

    #[test]
    fn grown_delay_beyond_budget_stops() {
        let policy = RecoveryPolicy {
            max_elapsed: Duration::from_millis(100),
            retry_delay: Duration::from_millis(200),
            ..RecoveryPolicy::default()
        };
        let mut machine = RecoveryMachine::new(policy);
        assert_eq!(
            machine.on_classified_failure(&error(ErrorKind::Timeout), Duration::ZERO),
            RecoveryAction::Stop {
                reason: StopReason::DelayExceedsBudget
            }
        );
    }

    #[test]
    fn blueprint_failure_rekey_matches_classified_integrity() {
        let mut machine = RecoveryMachine::new(RecoveryPolicy::default());
        let failure = failure_from(ErrorKind::Integrity, Recovery::Rekey);
        assert_eq!(
            machine.on_failure(&failure, None, Duration::ZERO),
            RecoveryAction::Rekey
        );
    }

    #[test]
    fn reset_starts_a_new_session() {
        let mut machine = RecoveryMachine::new(RecoveryPolicy::default());
        machine.on_classified_failure(&error(ErrorKind::Permanent), Duration::ZERO);
        machine.reset();
        assert_eq!(machine.attempts(), 0);
        assert_eq!(
            machine.on_classified_failure(&error(ErrorKind::Timeout), Duration::ZERO),
            RecoveryAction::Delay {
                duration: Duration::from_millis(200)
            }
        );
    }

    #[test]
    fn recovery_follow_up_retries_after_pair() {
        assert_eq!(Recovery::Pair.follow_up(), Some(Recovery::Retry));
        assert_eq!(Recovery::Retry.follow_up(), None);
        assert_eq!(Recovery::Stop.follow_up(), None);
    }
}
