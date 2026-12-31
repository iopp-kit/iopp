//! HTTP session client factory and request execution (reqwest).

mod auth;
mod settings;

pub use auth::{BearerTokenAuth, RefreshableAuth, SingleFlightRefresh};
pub use settings::BaseIntegrationSettings;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use reqwest::blocking::Client as BlockingClient;
use reqwest::Client as AsyncClient;
use serde_json::Value;

use crate::transport::{
    classify_response_with_hooks, local_rate_limited_error, provider_rate_limited_error,
    CircuitState, ClassifyInput, IntegrationError, IntegrationErrorKind, RateLimitBucket,
    ResponseClassifier, RetryPolicy, RouteIntervalLimiter, TransportSettings, TrustStore, WriteGate,
};
use crate::transport::evaluate_retry;

const REDACTED_HEADERS: [&str; 3] = ["authorization", "proxy-authorization", "x-api-key"];

pub fn redact_headers(headers: &[(String, String)]) -> Vec<(String, String)> {
    headers
        .iter()
        .map(|(k, v)| {
            if REDACTED_HEADERS
                .iter()
                .any(|h| h.eq_ignore_ascii_case(k))
            {
                (k.clone(), "***".into())
            } else {
                (k.clone(), v.clone())
            }
        })
        .collect()
}

fn build_timeout(settings: &TransportSettings) -> std::time::Duration {
    std::time::Duration::from_secs_f64(settings.read_timeout_s)
}

pub struct HttpClient {
    pub settings: BaseIntegrationSettings,
    inner: BlockingClient,
    retry_policy: RetryPolicy,
    rate_limit: Option<Mutex<RateLimitBucket>>,
    circuits: Mutex<HashMap<String, CircuitState>>,
    write_gate: Option<Arc<dyn WriteGate>>,
    route_limiter: Option<RouteIntervalLimiter>,
    classifier: Option<Arc<dyn ResponseClassifier>>,
}

impl HttpClient {
    pub fn blocking(settings: BaseIntegrationSettings) -> Result<Self, reqwest::Error> {
        build_blocking_client(settings)
    }

    pub fn get(&self, url: &str) -> Result<reqwest::blocking::Response, IntegrationError> {
        self.request(reqwest::Method::GET, url, false, None)
    }

    pub fn request(
        &self,
        method: reqwest::Method,
        url: &str,
        is_write: bool,
        route_template: Option<&str>,
    ) -> Result<reqwest::blocking::Response, IntegrationError> {
        let policy = &self.retry_policy;
        let started = Instant::now();
        let mut attempt = 0u32;
        loop {
            attempt += 1;
            match self.send_once(method.clone(), url, is_write, route_template) {
                Ok(response) => return Ok(response),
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

    fn send_once(
        &self,
        method: reqwest::Method,
        url: &str,
        is_write: bool,
        route_template: Option<&str>,
    ) -> Result<reqwest::blocking::Response, IntegrationError> {
        if is_write {
            if let Some(ref gate) = self.write_gate {
                gate.refuse_before_send()?;
            }
        }
        if let (Some(limiter), Some(route)) = (&self.route_limiter, route_template) {
            limiter.wait_or_raise(route)?;
        }

        let host = reqwest::Url::parse(url)
            .ok()
            .and_then(|u| u.host_str().map(str::to_string))
            .unwrap_or_else(|| "unknown".into());

        let now = Instant::now();
        {
            let mut circuits = self.circuits.lock().expect("circuits");
            let circuit = circuits
                .entry(host.clone())
                .or_insert_with(CircuitState::default);
            circuit.before_request(now)?;
        }

        if let Some(ref bucket) = self.rate_limit {
            let mut b = bucket.lock().expect("rate limit");
            if !b.allow(Instant::now()) {
                return Err(local_rate_limited_error(None));
            }
        }

        let response = self
            .inner
            .request(method, url)
            .send()
            .map_err(map_request_error)?;

        let status = response.status().as_u16();
        if status < 400 {
            let mut circuits = self.circuits.lock().expect("circuits");
            if let Some(circuit) = circuits.get_mut(&host) {
                circuit.record_success();
            }
            return Ok(response);
        }

        let headers: Vec<(String, String)> = response
            .headers()
            .iter()
            .filter_map(|(k, v)| v.to_str().ok().map(|val| (k.as_str().to_string(), val.to_string())))
            .collect();

        let body_bytes = response.bytes().map_err(map_request_error)?;
        let body_json: Option<Value> = serde_json::from_slice(&body_bytes).ok();

        let classify_input = ClassifyInput {
            status,
            headers: &headers,
            body_json: body_json.clone(),
        };
        let mut err = classify_response_with_hooks(classify_input, self.classifier.as_deref())
            .unwrap_or_else(|| IntegrationError {
                kind: IntegrationErrorKind::Permanent,
                message: format!("HTTP {status}"),
                http_status: Some(status),
                provider_request_id: None,
                retry_after_s: None,
                retryable_override: Some(false),
            });

        if err.kind == IntegrationErrorKind::RateLimited {
            err = provider_rate_limited_error(err.retry_after_s);
            err.http_status = Some(status);
        }

        {
            let mut circuits = self.circuits.lock().expect("circuits");
            if let Some(circuit) = circuits.get_mut(&host) {
                circuit.record_failure(Instant::now());
            }
        }
        Err(err)
    }
}

fn map_request_error(error: reqwest::Error) -> IntegrationError {
    IntegrationError {
        kind: IntegrationErrorKind::Transient,
        message: error.to_string(),
        http_status: None,
        provider_request_id: None,
        retry_after_s: None,
        retryable_override: None,
    }
}

pub fn build_blocking_client(
    settings: BaseIntegrationSettings,
) -> Result<HttpClient, reqwest::Error> {
    let transport = &settings.transport;
    let mut builder = BlockingClient::builder()
        .user_agent(transport.user_agent.clone())
        .timeout(build_timeout(transport))
        .connect_timeout(std::time::Duration::from_secs_f64(transport.connect_timeout_s))
        .pool_max_idle_per_host(transport.max_connections as usize);

    match transport.trust_store {
        TrustStore::Os => {}
        TrustStore::Certifi => {
            builder = builder.tls_built_in_root_certs(true);
        }
    }

    let inner = builder.build()?;
    let retry_policy = RetryPolicy::from(settings.retry_policy.clone());

    Ok(HttpClient {
        settings,
        inner,
        retry_policy,
        rate_limit: None,
        circuits: Mutex::new(HashMap::new()),
        write_gate: None,
        route_limiter: None,
        classifier: None,
    })
}

pub struct AsyncHttpClient {
    inner: AsyncClient,
    settings: BaseIntegrationSettings,
}

pub fn build_async_client(settings: BaseIntegrationSettings) -> Result<AsyncHttpClient, reqwest::Error> {
    let transport = &settings.transport;
    let inner = AsyncClient::builder()
        .user_agent(transport.user_agent.clone())
        .timeout(build_timeout(transport))
        .connect_timeout(std::time::Duration::from_secs_f64(transport.connect_timeout_s))
        .build()?;
    Ok(AsyncHttpClient { inner, settings })
}

impl AsyncHttpClient {
    pub fn inner(&self) -> &AsyncClient {
        &self.inner
    }

    pub fn settings(&self) -> &BaseIntegrationSettings {
        &self.settings
    }
}
