use http::{
    BaseIntegrationSettings, HttpClient, IntegrationErrorKind, RetryPolicySettings, TransportSettings,
};
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn client_settings() -> BaseIntegrationSettings {
    BaseIntegrationSettings {
        transport: TransportSettings {
            user_agent: "iopp-test".into(),
            ..Default::default()
        },
        retry_policy: RetryPolicySettings {
            max_attempts: 3,
            max_elapsed_s: 5.0,
        },
        ..Default::default()
    }
}

#[test]
fn retry_with_transient_errors_until_success() {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("runtime");
    rt.block_on(async {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/items"))
            .respond_with(ResponseTemplate::new(503).set_body_json(serde_json::json!({"message": "try again"})))
            .up_to_n_times(2)
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/items"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"ok": true})))
            .mount(&server)
            .await;

        let url = format!("{}/items", server.uri());
        let settings = client_settings();
        let status = tokio::task::spawn_blocking(move || {
            let client = HttpClient::blocking(settings).expect("client");
            client.get(&url).expect("success").status()
        })
        .await
        .expect("join");
        assert_eq!(status, 200);
    });
}

#[test]
fn retry_with_not_found_is_not_retried() {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("runtime");
    rt.block_on(async {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/items"))
            .respond_with(ResponseTemplate::new(404).set_body_json(serde_json::json!({"message": "missing"})))
            .mount(&server)
            .await;

        let url = format!("{}/items", server.uri());
        let settings = client_settings();
        let kind = tokio::task::spawn_blocking(move || {
            let client = HttpClient::blocking(settings).expect("client");
            client.get(&url).expect_err("error").kind
        })
        .await
        .expect("join");
        assert_eq!(kind, IntegrationErrorKind::NotFound);
    });
}