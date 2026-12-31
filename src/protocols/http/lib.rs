//! HTTP session protocol kit.

pub mod integration;
pub mod transport;

pub use integration::client::{
    build_async_client, build_blocking_client, redact_headers, AsyncHttpClient, BaseIntegrationSettings,
    BearerTokenAuth, HttpClient, RefreshableAuth, SingleFlightRefresh,
};
pub use kernel::{
    CursorPaginator, LinkHeaderPaginator, OffsetPaginator, PageTokenPaginator, PaginatedListConfig,
    PaginationStrategy, TransferDirection,
};
pub use transport::{
    classify_response, make_idempotency_key, CallableWriteGate, CircuitPhase, CircuitState,
    evaluate_retry, host_or_disabled_write_gate, IntegrationError,
    IntegrationErrorKind, local_rate_limited_error, parse_retry_after, provider_rate_limited_error,
    refused_before_send_error, RetryDecision, RetryPolicy, run_with_retry, RateLimitBucket,
    RouteIntervalLimiter, RetryPolicySettings, TransportSettings, TrustStore, WriteRefusedError,
    BodySubstringRateLimitClassifier, ResponseClassifier,
};