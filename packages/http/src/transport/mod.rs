//! Session transport policy: errors, retries, limits, circuit breaking, write gates.

mod circuit;
mod errors;
mod gates;
mod hooks;
mod idempotency;
mod rate_limit;
mod retry;
mod route_interval;
mod settings;

pub use circuit::{CircuitPhase, CircuitState};
pub use errors::{
    classify_response, refused_before_send_error, ClassifyInput, IntegrationError,
    IntegrationErrorKind, WriteRefusedError,
};
pub use gates::{host_or_disabled_write_gate, CallableWriteGate};
pub use hooks::{
    classify_response_with_hooks, BodySubstringRateLimitClassifier, ResponseClassifier, WriteGate,
};
pub use idempotency::make_idempotency_key;
pub use rate_limit::{
    local_rate_limited_error, provider_rate_limited_error, RateLimitBucket,
};
pub use retry::{evaluate_retry, parse_retry_after, RetryDecision, RetryPolicy, run_with_retry};
pub use route_interval::RouteIntervalLimiter;
pub use settings::{RetryPolicySettings, TransportSettings, TrustStore};