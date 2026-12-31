use std::time::{Duration, Instant};

use super::errors::{IntegrationError, IntegrationErrorKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CircuitPhase {
    Closed,
    Open,
    HalfOpen,
}

#[derive(Debug, Clone)]
pub struct CircuitState {
    pub phase: CircuitPhase,
    pub consecutive_failures: u32,
    pub failure_threshold: u32,
    pub recovery_timeout: Duration,
    pub opened_at: Option<Instant>,
}

impl Default for CircuitState {
    fn default() -> Self {
        Self {
            phase: CircuitPhase::Closed,
            consecutive_failures: 0,
            failure_threshold: 3,
            recovery_timeout: Duration::from_secs(30),
            opened_at: None,
        }
    }
}

impl CircuitState {
    pub fn before_request(&mut self, now: Instant) -> Result<(), IntegrationError> {
        if self.phase == CircuitPhase::Open {
            let opened = self.opened_at.expect("open circuit has opened_at");
            if now.duration_since(opened) >= self.recovery_timeout {
                self.phase = CircuitPhase::HalfOpen;
                return Ok(());
            }
            return Err(IntegrationError {
                kind: IntegrationErrorKind::Transient,
                message: "Circuit is open for host".into(),
                http_status: None,
                provider_request_id: None,
                retry_after_s: None,
                retryable_override: Some(false),
            });
        }
        Ok(())
    }

    pub fn record_success(&mut self) {
        self.phase = CircuitPhase::Closed;
        self.consecutive_failures = 0;
        self.opened_at = None;
    }

    pub fn record_failure(&mut self, now: Instant) {
        self.consecutive_failures += 1;
        if self.consecutive_failures >= self.failure_threshold {
            self.phase = CircuitPhase::Open;
            self.opened_at = Some(now);
        }
    }
}