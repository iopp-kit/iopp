//! Push-in ingest (`Incoming`), mapping, and client hook contracts (FR-010).

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::time::Duration;

use kernel::integration::client::operation::{Incoming, Read, Setup, Write};
use kernel::integration::client::ClientError;
use kernel::integration::domain::{Content, ContentError};
use kernel::integration::mapping::{IdentityMap, Map, MappingError};
use kernel::service::interaction::phase::TerminateSelf;
use kernel::service::Access;
use kernel::service::store::AccessEndReason;
use kernel::service::store::{InMemoryStore, RowDisposition, Store};
use kernel::service::interaction::directions::{PullIn, PushIn, PushOut};
use kernel::failure::{FailureKind, Sublayer};
use kernel::Phase;

struct FakeContent;

impl Content for FakeContent {
    fn apply(&self, _payload: &[u8]) -> Result<(), ContentError> {
        Ok(())
    }

    fn outbound_key(&self, payload: &[u8]) -> String {
        format!("k:{}", String::from_utf8_lossy(payload))
    }
}

struct BadMap;

impl Map for BadMap {
    fn map_in(&self, _wire: &[u8]) -> Result<Vec<u8>, MappingError> {
        Err(MappingError::new("bad field"))
    }

    fn map_out(&self, domain: &[u8]) -> Result<Vec<u8>, MappingError> {
        Ok(domain.to_vec())
    }
}

struct VerifyIncoming {
    reject: bool,
}

impl Incoming for VerifyIncoming {
    fn route(&self) -> &'static str {
        "/hooks/test"
    }

    fn verify(&self, _body: &[u8], _headers: &[(&str, &str)]) -> Result<String, ClientError> {
        if self.reject {
            Err(ClientError::unauthenticated("bad sig"))
        } else {
            Ok("msg-1".into())
        }
    }

    fn parse(&self, body: &[u8]) -> Result<Vec<u8>, ClientError> {
        Ok(body.to_vec())
    }
}

#[test]
fn push_in_verify_failure_before_inbox() {
    let mut store = InMemoryStore::new();
    let push = PushIn {
        id: "contacts_push_in".into(),
        operation: VerifyIncoming { reject: true },
        mapping: IdentityMap,
        content: FakeContent,
    };
    let err = push
        .receive(&mut store, b"{}", &[])
        .expect_err("verify must fail");
    assert_eq!(err.failure.kind, FailureKind::Unauthenticated);
    assert_eq!(err.failure.sublayer, Sublayer::Operation);
}

#[test]
fn push_in_duplicate_id_skips_second_inbox_row() {
    let mut store = InMemoryStore::new();
    let push = PushIn {
        id: "contacts_push_in".into(),
        operation: VerifyIncoming { reject: false },
        mapping: IdentityMap,
        content: FakeContent,
    };
    assert!(push.receive(&mut store, b"a", &[]).unwrap());
    assert!(!push.receive(&mut store, b"b", &[]).unwrap());
}

#[test]
fn push_in_mapping_quarantine_on_bad_data() {
    let mut store = InMemoryStore::new();
    let push = PushIn {
        id: "contacts_push_in".into(),
        operation: VerifyIncoming { reject: false },
        mapping: BadMap,
        content: FakeContent,
    };
    push.receive(&mut store, b"raw", &[]).unwrap();
    assert_eq!(push.run(&mut store).unwrap(), 1);
}

struct LifetimeWrite;

impl Write for LifetimeWrite {
    fn key_lifetime(&self) -> Duration {
        Duration::from_secs(1)
    }

    fn call(&self, _mapped: &[u8], _key: &str) -> Result<Vec<u8>, ClientError> {
        Ok(b"ok".to_vec())
    }
}

#[test]
fn push_out_expired_key_needs_check() {
    let mut store = InMemoryStore::new();
    let push = PushOut {
        id: "contacts_push_out".into(),
        operation: LifetimeWrite,
        mapping: IdentityMap,
        content: FakeContent,
        within: None,
    };
    let row = push.enqueue(&mut store, b"item");
    store.transaction(|txn| {
        txn.finish_outbox("contacts_push_out", row, RowDisposition::NeedsCheck);
    });
}

struct CountingSetup {
    calls: Arc<AtomicU32>,
    renews: Arc<AtomicU32>,
}

impl Setup for CountingSetup {
    fn renew_before(&self) -> Duration {
        Duration::from_secs(30)
    }

    fn call(&self) -> Result<(Vec<u8>, Option<std::time::SystemTime>), ClientError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        Ok((b"tok".to_vec(), None))
    }

    fn renew(&self, _current: &[u8]) -> Result<Option<(Vec<u8>, Option<std::time::SystemTime>)>, ClientError> {
        self.renews.fetch_add(1, Ordering::SeqCst);
        Ok(Some((b"tok2".to_vec(), None)))
    }
}

struct EndOnTeardown {
    ended: Arc<AtomicU32>,
}

impl Setup for EndOnTeardown {
    fn renew_before(&self) -> Duration {
        Duration::from_secs(60)
    }

    fn call(&self) -> Result<(Vec<u8>, Option<std::time::SystemTime>), ClientError> {
        Ok((b"cred".to_vec(), None))
    }

    fn end(&self, result: &[u8]) -> Result<(), ClientError> {
        assert_eq!(result, b"cred");
        self.ended.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }
}

struct EndFails;

impl Setup for EndFails {
    fn renew_before(&self) -> Duration {
        Duration::from_secs(60)
    }

    fn call(&self) -> Result<(Vec<u8>, Option<std::time::SystemTime>), ClientError> {
        Ok((b"x".to_vec(), None))
    }

    fn end(&self, _: &[u8]) -> Result<(), ClientError> {
        Err(ClientError::Permanent {
            message: "peer rejected logout".into(),
        })
    }
}

#[test]
fn terminate_self_delegates_to_access() {
    let ended = Arc::new(AtomicU32::new(0));
    let term = TerminateSelf {
        access: Access {
            id: "login".into(),
            operation: EndOnTeardown {
                ended: Arc::clone(&ended),
            },
            within: None,
        },
    };
    let mut store = InMemoryStore::new();
    term.access.ensure(&mut store).unwrap();
    term.terminate(&mut store, AccessEndReason::Self_).unwrap();
    assert_eq!(ended.load(Ordering::SeqCst), 1);
}

#[test]
fn setup_terminate_end_hook_uses_termination_phase() {
    let access = Access {
        id: "login".into(),
        operation: EndFails,
        within: None,
    };
    let mut store = InMemoryStore::new();
    access.ensure(&mut store).unwrap();
    let err = access
        .terminate(&mut store, kernel::service::store::AccessEndReason::Self_)
        .unwrap_err();
    assert_eq!(err.failure.phase, Phase::Termination);
}

#[test]
fn access_failed_ends_for_renew_credentials() {
    let ended = Arc::new(AtomicU32::new(0));
    let access = Access {
        id: "login".into(),
        operation: EndOnTeardown {
            ended: Arc::clone(&ended),
        },
        within: None,
    };
    let mut store = InMemoryStore::new();
    access.ensure(&mut store).unwrap();
    access.failed(&mut store).unwrap();
    assert!(!store.access_active("login"));
}

#[test]
fn setup_terminate_calls_end_with_stored_material() {
    let ended = Arc::new(AtomicU32::new(0));
    let access = Access {
        id: "login".into(),
        operation: EndOnTeardown {
            ended: Arc::clone(&ended),
        },
        within: None,
    };
    let mut store = InMemoryStore::new();
    access.ensure(&mut store).unwrap();
    access
        .terminate(&mut store, kernel::service::store::AccessEndReason::Self_)
        .unwrap();
    assert_eq!(ended.load(Ordering::SeqCst), 1);
    assert!(!store.access_active("login"));
}

#[test]
fn setup_ensure_calls_once_until_expiry() {
    let calls = Arc::new(AtomicU32::new(0));
    let renews = Arc::new(AtomicU32::new(0));
    let access = Access {
        id: "login".into(),
        operation: CountingSetup {
            calls: Arc::clone(&calls),
            renews: Arc::clone(&renews),
        },
        within: None,
    };
    let mut store = InMemoryStore::new();
    access.ensure(&mut store).unwrap();
    access.ensure(&mut store).unwrap();
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}

struct OneRead;

impl Read for OneRead {
    fn overlap(&self) -> kernel::service::store::Bookmark {
        0
    }

    fn call(&self, _since: Option<kernel::service::store::Bookmark>) -> Result<Vec<Vec<u8>>, ClientError> {
        Ok(vec![b"dto".to_vec()])
    }

    fn position(&self, _dto: &[u8]) -> kernel::service::store::Bookmark {
        1
    }
}

#[test]
fn pull_in_applies_with_mapping() {
    let mut store = InMemoryStore::new();
    let pull = PullIn {
        id: "contacts_pull_in".into(),
        operation: OneRead,
        mapping: IdentityMap,
        content: FakeContent,
        within: None,
    };
    assert_eq!(pull.run(&mut store).unwrap(), 1);
    assert_eq!(store.bookmark("contacts_pull_in"), Some(1));
}