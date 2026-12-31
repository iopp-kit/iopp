use serde_json::Value;

use super::errors::{classify_response, ClassifyInput, IntegrationError, IntegrationErrorKind};

pub trait ResponseClassifier: Send + Sync {
    fn classify(&self, input: &ClassifyInput<'_>) -> Option<IntegrationError>;
}

pub trait WriteGate: Send + Sync {
    fn refuse_before_send(&self) -> Result<(), IntegrationError>;
}

pub fn classify_response_with_hooks(
    input: ClassifyInput<'_>,
    classifier: Option<&dyn ResponseClassifier>,
) -> Option<IntegrationError> {
    if let Some(c) = classifier {
        if let Some(err) = c.classify(&input) {
            return Some(err);
        }
    }
    classify_response(&input)
}

pub struct BodySubstringRateLimitClassifier {
    pub needle: String,
}

impl ResponseClassifier for BodySubstringRateLimitClassifier {
    fn classify(&self, input: &ClassifyInput<'_>) -> Option<IntegrationError> {
        let body_str = input.body_json.as_ref().map(|v| v.to_string())?;
        if body_str.contains(&self.needle) {
            return Some(IntegrationError {
                kind: IntegrationErrorKind::RateLimited,
                message: "Body matched rate-limit substring classifier".into(),
                http_status: Some(input.status),
                provider_request_id: None,
                retry_after_s: None,
                retryable_override: None,
            });
        }
        None
    }
}

#[allow(dead_code)]
fn _body_as_message(payload: &Value) -> Option<String> {
    if let Value::Array(arr) = payload {
        if let Some(Value::String(s)) = arr.first() {
            return Some(s.clone());
        }
    }
    None
}