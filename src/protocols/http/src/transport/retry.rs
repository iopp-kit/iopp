use std::future::Future;
use std::time::{Duration, Instant};

use super::errors::{IntegrationError, IntegrationErrorKind};
use super::settings::RetryPolicySettings;

#[derive(Debug, Clone)]
pub struct RetryPolicy {
    pub max_attempts: u32,
    pub max_elapsed: Duration,
    pub retryable: Vec<IntegrationErrorKind>,
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            max_attempts: 3,
            max_elapsed: Duration::from_secs(10),
            retryable: vec![
                IntegrationErrorKind::Transient,
                IntegrationErrorKind::RateLimited,
            ],
        }
    }
}

impl From<RetryPolicySettings> for RetryPolicy {
    fn from(s: RetryPolicySettings) -> Self {
        Self {
            max_attempts: s.max_attempts,
            max_elapsed: Duration::from_secs_f64(s.max_elapsed_s),
            retryable: vec![
                IntegrationErrorKind::Transient,
                IntegrationErrorKind::RateLimited,
            ],
        }
    }
}

static FAST_RETRY_MODE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn enable_fast_retry_mode() {
    FAST_RETRY_MODE.store(true, std::sync::atomic::Ordering::SeqCst);
}

pub fn reset_fast_retry_mode() {
    FAST_RETRY_MODE.store(false, std::sync::atomic::Ordering::SeqCst);
}

pub fn fast_retry_mode_enabled() -> bool {
    FAST_RETRY_MODE.load(std::sync::atomic::Ordering::SeqCst)
}

pub fn parse_retry_after(value: Option<&str>) -> Option<f64> {
    let delay: f64 = value?.parse().ok()?;
    if delay < 0.0 {
        None
    } else {
        Some(delay)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct RetryDecision {
    pub should_retry: bool,
    pub delay: Duration,
    pub reason: &'static str,
}

pub fn evaluate_retry(
    error: &IntegrationError,
    attempt: u32,
    started_at: Instant,
    policy: &RetryPolicy,
) -> RetryDecision {
    if attempt >= policy.max_attempts {
        return RetryDecision {
            should_retry: false,
            delay: Duration::ZERO,
            reason: "attempt-cap",
        };
    }
    if !policy.retryable.contains(&error.kind) || !error.retryable() {
        return RetryDecision {
            should_retry: false,
            delay: Duration::ZERO,
            reason: "non-retryable",
        };
    }

    let retry_after = error.retry_after_s;
    let elapsed = started_at.elapsed();
    let remaining = policy.max_elapsed.saturating_sub(elapsed);
    if remaining.is_zero() {
        return RetryDecision {
            should_retry: false,
            delay: Duration::ZERO,
            reason: "budget-exhausted",
        };
    }
    if fast_retry_mode_enabled() {
        return RetryDecision {
            should_retry: true,
            delay: Duration::ZERO,
            reason: "fast-retry-mode",
        };
    }

  let delay_s = retry_after.unwrap_or(0.0).min(remaining.as_secs_f64());
    if let Some(ra) = retry_after {
        if ra > remaining.as_secs_f64() {
            return RetryDecision {
                should_retry: false,
                delay: Duration::ZERO,
                reason: "retry-after-exceeds-budget",
            };
        }
    }
    RetryDecision {
        should_retry: true,
        delay: Duration::from_secs_f64(delay_s),
        reason: "policy",
    }
}

pub fn run_with_retry<T, F>(mut operation: F, policy: &RetryPolicy) -> Result<T, IntegrationError>
where
    F: FnMut() -> Result<T, IntegrationError>,
{
    let started = Instant::now();
    let mut attempt = 0;
    loop {
        attempt += 1;
        match operation() {
            Ok(value) => return Ok(value),
            Err(err) => {
                let decision = evaluate_retry(&err, attempt, started, policy);
                if !decision.should_retry {
                    return Err(err);
                }
                if !decision.delay.is_zero() {
                    std::thread::sleep(decision.delay);
                }
            }
        }
    }
}

pub async fn run_with_retry_async<T, F, Fut>(mut operation: F, policy: &RetryPolicy) -> Result<T, IntegrationError>
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<T, IntegrationError>>,
{
    let started = Instant::now();
    let mut attempt = 0;
    loop {
        attempt += 1;
        match operation().await {
            Ok(value) => return Ok(value),
            Err(err) => {
                let decision = evaluate_retry(&err, attempt, started, policy);
                if !decision.should_retry {
                    return Err(err);
                }
                if !decision.delay.is_zero() {
                    tokio::time::sleep(decision.delay).await;
                }
            }
        }
    }
}