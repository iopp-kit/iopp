//! Push-out confirmation phase, status-report ingress, establishment runners, store edges.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::time::Duration;

use kernel::integration::client::operation::Write;
use kernel::integration::client::{resolve_status_report, ClientError, StatusReport};
use kernel::integration::domain::{Content, ContentError};
use kernel::integration::mapping::{IdentityMap, Map, MappingError};
use kernel::service::interaction::directions::PushOut;
use kernel::service::interaction::phase::{EstablishSelf, WriteConfirmOut};
use kernel::service::store::InMemoryStore;
use kernel::Store;
use kernel::service::Access;
struct WriteReply;

impl Write for WriteReply {
    fn key_lifetime(&self) -> Duration {
        Duration::from_secs(3600)
    }

    fn call(&self, _: &[u8], key: &str) -> Result<Vec<u8>, ClientError> {
        Ok(format!("peer-ack:{key}").into_bytes())
    }
}

#[derive(Clone)]
struct CountConfirm {
    count: Arc<AtomicU32>,
    fail: bool,
}

impl Content for CountConfirm {
    fn apply(&self, _: &[u8]) -> Result<(), ContentError> {
        Ok(())
    }

    fn outbound_key(&self, payload: &[u8]) -> String {
        format!("k:{}", String::from_utf8_lossy(payload))
    }

    fn confirm(&self, reply: &[u8]) -> Result<(), ContentError> {
        if self.fail {
            return Err(ContentError::transport_shaped("reject ack"));
        }
        assert!(String::from_utf8_lossy(reply).starts_with("peer-ack:"));
        self.count.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }
}

#[test]
fn write_confirm_out_runs_at_confirmation_phase() {
    let count = Arc::new(AtomicU32::new(0));
    let content = CountConfirm {
        count: Arc::clone(&count),
        fail: false,
    };
    let push = PushOut {
        id: "svc".into(),
        operation: WriteReply,
        mapping: IdentityMap,
        content: content.clone(),
        within: None,
    };
    let confirm = WriteConfirmOut {
        id: "svc".into(),
        content,
    };
    let mut store = InMemoryStore::new();
    push.enqueue(&mut store, b"x");
    push.run(&mut store, Duration::from_secs(10)).unwrap();
    assert_eq!(count.load(Ordering::SeqCst), 0);
    assert_eq!(confirm.run(&mut store, Duration::from_secs(10)).unwrap(), 1);
    assert_eq!(count.load(Ordering::SeqCst), 1);
}

#[test]
fn write_confirm_failure_retries_without_dropping_reply() {
    let count = Arc::new(AtomicU32::new(0));
    let content = CountConfirm {
        count: Arc::clone(&count),
        fail: true,
    };
    let push = PushOut {
        id: "svc".into(),
        operation: WriteReply,
        mapping: IdentityMap,
        content: content.clone(),
        within: None,
    };
    let confirm = WriteConfirmOut {
        id: "svc".into(),
        content: content.clone(),
    };
    let mut store = InMemoryStore::new();
    push.enqueue(&mut store, b"x");
    push.run(&mut store, Duration::from_secs(10)).unwrap();
    assert_eq!(confirm.run(&mut store, Duration::from_secs(10)).unwrap(), 0);
    let mut content_ok = content;
    content_ok.fail = false;
    let confirm_ok = WriteConfirmOut {
        id: "svc".into(),
        content: content_ok,
    };
    assert_eq!(confirm_ok.run(&mut store, Duration::from_secs(10)).unwrap(), 1);
}

struct StatusRoute;

impl StatusReport for StatusRoute {
    fn route(&self) -> &'static str {
        "/hooks/job-status"
    }

    fn verify(&self, _: &[u8], _: &[(&str, &str)]) -> Result<String, ClientError> {
        Ok("msg".into())
    }

    fn parse(&self, body: &[u8]) -> Result<Vec<u8>, ClientError> {
        Ok(body.to_vec())
    }
}

#[test]
fn resolve_status_report_matches_route() {
    let table = [("ignored", StatusRoute)];
    assert!(resolve_status_report("/hooks/job-status", &table).is_some());
    assert!(resolve_status_report("/other", &table).is_none());
}

struct LoginSetup;

impl kernel::integration::client::Setup for LoginSetup {
    fn renew_before(&self) -> Duration {
        Duration::from_secs(60)
    }

    fn call(&self) -> Result<(Vec<u8>, Option<std::time::SystemTime>), ClientError> {
        Ok((b"tok".to_vec(), None))
    }
}

#[test]
fn establish_self_wraps_access_ensure() {
    let mut store = InMemoryStore::new();
    let est = EstablishSelf {
        access: Access {
            id: "login".into(),
            operation: LoginSetup,
            within: None,
        },
    };
    est.establish(&mut store).unwrap();
    assert!(store.access_active("login"));
}

#[test]
fn push_out_skips_when_access_suspended() {
    let content = CountConfirm {
        count: Arc::new(AtomicU32::new(0)),
        fail: false,
    };
    let push = PushOut {
        id: "svc".into(),
        operation: WriteReply,
        mapping: IdentityMap,
        content,
        within: Some("login".into()),
    };
    let mut store = InMemoryStore::new();
    push.enqueue(&mut store, b"x");
    assert_eq!(push.run(&mut store, Duration::from_secs(10)).unwrap(), 0);
    store.save_access("login", b"c", None, None).unwrap();
    assert_eq!(push.run(&mut store, Duration::from_secs(10)).unwrap(), 1);
}

struct DummyMap;

impl Map for DummyMap {
    fn map_in(&self, wire: &[u8]) -> Result<Vec<u8>, MappingError> {
        Ok(wire.to_vec())
    }

    fn map_out(&self, domain: &[u8]) -> Result<Vec<u8>, MappingError> {
        Ok(domain.to_vec())
    }
}

#[test]
fn awaiting_confirm_disposition_keeps_row_off_transfer_claim() {
    let push = PushOut {
        id: "svc".into(),
        operation: WriteReply,
        mapping: DummyMap,
        content: CountConfirm {
            count: Arc::new(AtomicU32::new(0)),
            fail: false,
        },
        within: None,
    };
    let mut store = InMemoryStore::new();
    push.enqueue(&mut store, b"x");
    push.run(&mut store, Duration::from_secs(10)).unwrap();
    assert!(
        store.claim_outbox("svc", 10, Duration::from_secs(5)).is_empty(),
        "transferred rows must not re-enter transfer claim"
    );
}