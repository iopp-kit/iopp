use std::time::Instant;

use super::errors::{IntegrationError, IntegrationErrorKind};

#[derive(Debug, Clone)]
pub struct RateLimitBucket {
    pub capacity: u32,
    pub refill_rate: f64,
    tokens: f64,
    updated_at: Option<Instant>,
}

impl RateLimitBucket {
    pub fn new(capacity: u32, refill_rate: f64) -> Result<Self, &'static str> {
        if capacity == 0 {
            return Err("capacity must be positive");
        }
        if refill_rate <= 0.0 {
            return Err("refill_rate must be positive");
        }
        Ok(Self {
            capacity,
            refill_rate,
            tokens: capacity as f64,
            updated_at: None,
        })
    }

    fn refill(&mut self, now: Instant) {
        if let Some(updated) = self.updated_at {
            let elapsed = now.duration_since(updated).as_secs_f64();
            self.tokens = (self.tokens + elapsed * self.refill_rate).min(self.capacity as f64);
        }
        self.updated_at = Some(now);
    }

    pub fn allow(&mut self, now: Instant) -> bool {
        self.refill(now);
        if self.tokens < 1.0 {
            return false;
        }
        self.tokens -= 1.0;
        true
    }

    pub fn sync_from_header(&mut self, remaining: Option<&str>, now: Instant) {
        let Some(remaining) = remaining else {
            return;
        };
        if let Ok(value) = remaining.parse::<f64>() {
            self.tokens = value.max(0.0);
            self.updated_at = Some(now);
        }
    }
}

pub fn local_rate_limited_error(retry_after_s: Option<f64>) -> IntegrationError {
    IntegrationError {
        kind: IntegrationErrorKind::RateLimited,
        message: "Local rate limit bucket is empty".into(),
        http_status: None,
        provider_request_id: None,
        retry_after_s,
        retryable_override: None,
    }
}

pub fn provider_rate_limited_error(retry_after_s: Option<f64>) -> IntegrationError {
    IntegrationError {
        kind: IntegrationErrorKind::RateLimited,
        message: "Provider rate limited the request".into(),
        http_status: None,
        provider_request_id: None,
        retry_after_s,
        retryable_override: None,
    }
}