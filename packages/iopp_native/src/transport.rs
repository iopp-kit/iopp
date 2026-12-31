use std::time::{Duration, Instant};

use http::transport::{
    evaluate_retry, make_idempotency_key, parse_retry_after, IntegrationError,
    IntegrationErrorKind, RetryPolicy,
};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyDict;

#[pyfunction]
#[pyo3(signature = (outbox_id, op))]
pub fn make_idempotency_key_py(outbox_id: &str, op: &str) -> String {
    make_idempotency_key(outbox_id, op)
}

#[pyfunction]
#[pyo3(signature = (value))]
pub fn parse_retry_after_py(value: Option<&str>) -> Option<f64> {
    parse_retry_after(value)
}

fn parse_error_kind(name: &str) -> PyResult<IntegrationErrorKind> {
    match name {
        "transient" => Ok(IntegrationErrorKind::Transient),
        "rate_limited" => Ok(IntegrationErrorKind::RateLimited),
        "authentication" => Ok(IntegrationErrorKind::Authentication),
        "validation" => Ok(IntegrationErrorKind::Validation),
        "not_found" => Ok(IntegrationErrorKind::NotFound),
        "permanent" => Ok(IntegrationErrorKind::Permanent),
        "refused_before_send" => Ok(IntegrationErrorKind::RefusedBeforeSend),
        _ => Err(PyValueError::new_err(format!("unknown error kind: {name}"))),
    }
}

#[pyfunction]
#[pyo3(signature = (
    kind,
    message,
    retryable_override,
    retry_after_s,
    attempt,
    elapsed_s,
    max_attempts,
    max_elapsed_s,
))]
pub fn evaluate_retry_py<'py>(
    py: Python<'py>,
    kind: &str,
    message: &str,
    retryable_override: Option<bool>,
    retry_after_s: Option<f64>,
    attempt: u32,
    elapsed_s: f64,
    max_attempts: u32,
    max_elapsed_s: f64,
) -> PyResult<Bound<'py, PyDict>> {
    let err = IntegrationError {
        kind: parse_error_kind(kind)?,
        message: message.to_string(),
        http_status: None,
        provider_request_id: None,
        retry_after_s,
        retryable_override,
    };
    let policy = RetryPolicy {
        max_attempts,
        max_elapsed: Duration::from_secs_f64(max_elapsed_s),
        retryable: vec![
            IntegrationErrorKind::Transient,
            IntegrationErrorKind::RateLimited,
        ],
    };
    let started = Instant::now() - Duration::from_secs_f64(elapsed_s);
    let decision = evaluate_retry(&err, attempt, started, &policy);
    let dict = PyDict::new(py);
    dict.set_item("should_retry", decision.should_retry)?;
    dict.set_item("delay_s", decision.delay.as_secs_f64())?;
    dict.set_item("reason", decision.reason)?;
    Ok(dict)
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(make_idempotency_key_py, m)?)?;
    m.add_function(wrap_pyfunction!(parse_retry_after_py, m)?)?;
    m.add_function(wrap_pyfunction!(evaluate_retry_py, m)?)?;
    Ok(())
}