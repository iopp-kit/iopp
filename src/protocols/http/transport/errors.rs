use std::time::Duration;

use kernel::{
    transport::{TransportKitError, TransportPhase, TransportSublayer},
    ErrorKind, Protocol, ProtocolError,
};
use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IntegrationErrorKind {
    Transient,
    RateLimited,
    Authentication,
    Validation,
    NotFound,
    Permanent,
    RefusedBeforeSend,
}

impl IntegrationErrorKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Transient => "transient",
            Self::RateLimited => "rate_limited",
            Self::Authentication => "authentication",
            Self::Validation => "validation",
            Self::NotFound => "not_found",
            Self::Permanent => "permanent",
            Self::RefusedBeforeSend => "refused_before_send",
        }
    }

    fn to_error_kind(self) -> ErrorKind {
        match self {
            Self::Transient => ErrorKind::Transient,
            Self::RateLimited => ErrorKind::RateLimited,
            Self::Authentication => ErrorKind::Authentication,
            Self::Validation => ErrorKind::Validation,
            Self::NotFound => ErrorKind::NotFound,
            Self::Permanent => ErrorKind::Permanent,
            Self::RefusedBeforeSend => ErrorKind::RefusedBeforeSend,
        }
    }
}

#[derive(Debug, Clone)]
pub struct IntegrationError {
    pub kind: IntegrationErrorKind,
    pub message: String,
    pub http_status: Option<u16>,
    pub provider_request_id: Option<String>,
    pub retry_after_s: Option<f64>,
    pub retryable_override: Option<bool>,
}

impl IntegrationError {
    pub fn retryable(&self) -> bool {
        if let Some(retryable) = self.retryable_override {
            return retryable;
        }
        matches!(
            self.kind,
            IntegrationErrorKind::Transient | IntegrationErrorKind::RateLimited
        )
    }
}

impl std::fmt::Display for IntegrationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for IntegrationError {}

impl ProtocolError for IntegrationError {
    fn protocol(&self) -> Protocol {
        Protocol::HTTP
    }

    fn kind(&self) -> ErrorKind {
        self.kind.to_error_kind()
    }

    fn retry_after(&self) -> Option<Duration> {
        self.retry_after_s
            .map(|s| Duration::from_secs_f64(s.max(0.0)))
    }
}

impl TransportKitError for IntegrationError {
    fn transport_sublayer(&self) -> TransportSublayer {
        TransportSublayer::Connection
    }

    fn transport_phase(&self) -> TransportPhase {
        TransportPhase::Transfer
    }
}

#[derive(Debug, Clone)]
pub struct WriteRefusedError(IntegrationError);

impl WriteRefusedError {
    pub fn new(message: impl Into<String>) -> Self {
        Self(IntegrationError {
            kind: IntegrationErrorKind::RefusedBeforeSend,
            message: message.into(),
            http_status: None,
            provider_request_id: None,
            retry_after_s: None,
            retryable_override: Some(false),
        })
    }
}

impl std::fmt::Display for WriteRefusedError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for WriteRefusedError {}

impl From<WriteRefusedError> for IntegrationError {
    fn from(value: WriteRefusedError) -> Self {
        value.0
    }
}

pub fn refused_before_send_error(message: impl Into<String>) -> WriteRefusedError {
    WriteRefusedError::new(message)
}

pub struct ClassifyInput<'a> {
    pub status: u16,
    pub headers: &'a [(String, String)],
    pub body_json: Option<Value>,
}

fn extract_provider_request_id(headers: &[(String, String)]) -> Option<String> {
    for key in ["x-request-id", "request-id", "x-correlation-id"] {
        if let Some((_, v)) = headers
            .iter()
            .find(|(h, _)| h.eq_ignore_ascii_case(key))
        {
            return Some(v.clone());
        }
    }
    None
}

fn extract_message(payload: &Value) -> Option<String> {
    for key in ["message", "error", "detail"] {
        if let Some(Value::String(s)) = payload.get(key) {
            let t = s.trim();
            if !t.is_empty() {
                return Some(t.to_string());
            }
        }
    }
    if let Some(Value::Array(arr)) = payload.get("") {
        if let Some(Value::String(s)) = arr.first() {
            return Some(s.clone());
        }
    }
    if let Value::Array(arr) = payload {
        if let Some(Value::String(s)) = arr.first() {
            return Some(s.clone());
        }
    }
    None
}

pub fn classify_response(input: &ClassifyInput<'_>) -> Option<IntegrationError> {
    let status_code = input.status;
    if status_code < 400 {
        return None;
    }

    let mut message = format!("Provider returned HTTP {status_code}");
    if let Some(ref payload) = input.body_json {
        if let Some(parsed) = extract_message(payload) {
            message = parsed;
        }
    }

    let provider_request_id = extract_provider_request_id(input.headers);
    let retry_after_header = input
        .headers
        .iter()
        .find(|(h, _)| h.eq_ignore_ascii_case("retry-after"))
        .map(|(_, v)| v.as_str());

    let mut retryable_override = None;
    let mut retry_after_s = None;

    let kind = if matches!(status_code, 408 | 425) || (500..=599).contains(&status_code) {
        IntegrationErrorKind::Transient
    } else if status_code == 429 {
        retryable_override = Some(retry_after_header != Some("0"));
        if let Some(h) = retry_after_header {
            retry_after_s = h.parse().ok();
        }
        IntegrationErrorKind::RateLimited
    } else if matches!(status_code, 401 | 403) {
        retryable_override = Some(false);
        IntegrationErrorKind::Authentication
    } else if status_code == 404 {
        retryable_override = Some(false);
        IntegrationErrorKind::NotFound
    } else if matches!(status_code, 400 | 409 | 422) {
        retryable_override = Some(false);
        IntegrationErrorKind::Validation
    } else {
        retryable_override = Some(false);
        IntegrationErrorKind::Permanent
    };

    Some(IntegrationError {
        kind,
        message,
        http_status: Some(status_code),
        provider_request_id,
        retry_after_s,
        retryable_override,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_taxonomy_mappings() {
        let cases = [
            (401, IntegrationErrorKind::Authentication),
            (404, IntegrationErrorKind::NotFound),
            (422, IntegrationErrorKind::Validation),
            (429, IntegrationErrorKind::RateLimited),
            (503, IntegrationErrorKind::Transient),
        ];
        for (status, kind) in cases {
            let fixture = ClassifyInput {
                status,
                headers: &[],
                body_json: Some(serde_json::json!({"message": format!("status={status}")})),
            };
            let err = classify_response(&fixture)
            .expect("error");
            assert_eq!(err.kind, kind);
        }
    }
}