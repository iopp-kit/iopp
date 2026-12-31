//! Features 051–056: outbox needs-check orchestration, confirm classification,
//! establishment ingress, bookmark overlap, quarantine, pull-in access gating.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::time::Duration;

use kernel::integration::client::operation::{Admit, Read, Setup, StatusCheck, Write};
use kernel::integration::client::ClientError;
use kernel::service::interaction::phase::{establish_self, receive_establish_peer};
use kernel::integration::domain::{Content, ContentError};
use kernel::integration::mapping::{IdentityMap, Map, MappingError};
use kernel::service::interaction::directions::{PullIn, PushOut};
use kernel::service::interaction::phase::{EstablishPeer, EstablishSelf, OutboxStatusCheck, WriteConfirmOut};
use kernel::service::store::{effective_since, InMemoryStore, RowDisposition};
use kernel::Store;

struct StatusDone;

impl StatusCheck for StatusDone {
    fn call(&self, key: &str) -> Result<Vec<u8>, ClientError> {
        Ok(format!("done:{key}").into_bytes())
    }
}

#[derive(Clone)]
struct StatusContent {
    applied: Arc<AtomicU32>,
    reject: bool,
}

impl Content for StatusContent {
    fn apply(&self, _: &[u8]) -> Result<(), ContentError> {
        Ok(())
    }

    fn outbound_key(&self, _: &[u8]) -> String {
        "k".into()
    }

    fn apply_status(&self, payload: &[u8]) -> Result<(), ContentError> {
        if self.reject {
            return Err(ContentError::domain("bad status"));
        }
        assert!(String::from_utf8_lossy(payload).starts_with("done:"));
        self.applied.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }
}

#[test]
fn needs_check_rows_claim_separately_and_finish_via_status_check() {
    let applied = Arc::new(AtomicU32::new(0));
    let check = OutboxStatusCheck {
        id: "svc".into(),
        operation: StatusDone,
        mapping: IdentityMap,
        content: StatusContent {
            applied: Arc::clone(&applied),
            reject: false,
        },
    };
    let mut store = InMemoryStore::new();
    let row = store.enqueue_outbox("svc", "idem-1", b"body");
    store.transaction(|txn| {
        txn.finish_outbox("svc", row, RowDisposition::NeedsCheck);
    });
    assert!(store.claim_outbox("svc", 10, Duration::from_secs(5)).is_empty());
    assert_eq!(check.run(&mut store, Duration::from_secs(5)).unwrap(), 1);
    assert_eq!(applied.load(Ordering::SeqCst), 1);
    assert!(store.claim_outbox_needs_check("svc", 10, Duration::from_secs(5)).is_empty());
}

struct LifetimeWrite;

impl Write for LifetimeWrite {
    fn key_lifetime(&self) -> Duration {
        Duration::from_secs(1)
    }

    fn call(&self, _: &[u8], _: &str) -> Result<Vec<u8>, ClientError> {
        Ok(b"peer".to_vec())
    }
}

#[test]
fn push_out_marks_expired_key_needs_check_not_transfer_claim() {
    let mut store = InMemoryStore::new();
    store.set_now(std::time::SystemTime::UNIX_EPOCH);
    let push = PushOut {
        id: "svc".into(),
        operation: LifetimeWrite,
        mapping: IdentityMap,
        content: StatusContent {
            applied: Arc::new(AtomicU32::new(0)),
            reject: false,
        },
        within: None,
    };
    push.enqueue(&mut store, b"x");
    store.set_now(std::time::SystemTime::UNIX_EPOCH + Duration::from_secs(5));
    push.run(&mut store, Duration::from_secs(5)).unwrap();
    assert!(store.claim_outbox("svc", 10, Duration::from_secs(5)).is_empty());
    assert_eq!(
        store
            .claim_outbox_needs_check("svc", 10, Duration::from_secs(5))
            .len(),
        1
    );
}

#[derive(Clone)]
struct FlakyConfirm {
    mode: Arc<AtomicU32>,
}

impl Content for FlakyConfirm {
    fn apply(&self, _: &[u8]) -> Result<(), ContentError> {
        Ok(())
    }

    fn outbound_key(&self, _: &[u8]) -> String {
        "k".into()
    }

    fn confirm(&self, _: &[u8]) -> Result<(), ContentError> {
        match self.mode.load(Ordering::SeqCst) {
            0 => Err(ContentError::transport_shaped("retry")),
            1 => Err(ContentError::domain("no")),
            _ => Ok(()),
        }
    }
}

struct WriteOk;

impl Write for WriteOk {
    fn key_lifetime(&self) -> Duration {
        Duration::from_secs(60)
    }

    fn call(&self, _: &[u8], _: &str) -> Result<Vec<u8>, ClientError> {
        Ok(b"reply".to_vec())
    }
}

#[test]
fn write_confirm_classifies_domain_vs_transport_failures() {
    let mode = Arc::new(AtomicU32::new(0));
    let content = FlakyConfirm {
        mode: Arc::clone(&mode),
    };
    let push = PushOut {
        id: "svc".into(),
        operation: WriteOk,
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
    push.run(&mut store, Duration::from_secs(5)).unwrap();
    assert_eq!(confirm.run(&mut store, Duration::from_secs(5)).unwrap(), 0);
    mode.store(2, Ordering::SeqCst);
    assert_eq!(
        confirm.run(&mut store, Duration::from_secs(5)).unwrap(),
        1,
        "transport-shaped keeps staged reply for retry"
    );

    let mode2 = Arc::new(AtomicU32::new(1));
    let content2 = FlakyConfirm {
        mode: Arc::clone(&mode2),
    };
    push.enqueue(&mut store, b"y");
    push.run(&mut store, Duration::from_secs(5)).unwrap();
    let confirm2 = WriteConfirmOut {
        id: "svc".into(),
        content: content2,
    };
    assert_eq!(confirm2.run(&mut store, Duration::from_secs(5)).unwrap(), 0);
    assert!(
        store.claim_outbox_confirm("svc", 10, Duration::from_secs(5)).is_empty(),
        "domain failure quarantines confirm row"
    );
}

struct LoginSetup;

impl Setup for LoginSetup {
    fn renew_before(&self) -> Duration {
        Duration::from_secs(60)
    }

    fn call(&self) -> Result<(Vec<u8>, Option<std::time::SystemTime>), ClientError> {
        Ok((b"tok".to_vec(), None))
    }
}

struct AdmitHook;

impl Admit for AdmitHook {
    fn route(&self) -> &'static str {
        "/hooks/admit"
    }

    fn verify(&self, _: &[u8], _: &[(&str, &str)]) -> Result<String, ClientError> {
        Ok("peer".into())
    }

    fn call(
        &self,
        _: &str,
        _: &[u8],
    ) -> Result<(Vec<u8>, Option<std::time::SystemTime>), ClientError> {
        Ok((b"peer-tok".to_vec(), None))
    }
}

#[test]
fn establishment_ingress_dispatches_self_and_peer() {
    let mut store = InMemoryStore::new();
    let self_table = [(
        "login",
        EstablishSelf {
            access: kernel::service::Access {
                id: "login".into(),
                operation: LoginSetup,
                within: None,
            },
        },
    )];
    establish_self(&mut store, "login", &self_table).unwrap();
    assert!(store.access_active("login"));

    let peer_table = [(
        "/hooks/admit",
        EstablishPeer {
            access: kernel::service::Access {
                id: "peer_sess".into(),
                operation: AdmitHook,
                within: None,
            },
        },
    )];
    receive_establish_peer(&mut store, "/hooks/admit", b"{}", &[], &peer_table).unwrap();
    assert!(store.access_active("peer_sess"));
}

#[test]
fn effective_since_saturating_overlap_matches_pull_resume() {
    assert_eq!(effective_since(Some(5), 10), Some(0));
    assert_eq!(effective_since(Some(20), 3), Some(17));
    assert_eq!(effective_since(None, 3), None);
}

struct OneRead;

impl Read for OneRead {
    fn overlap(&self) -> u64 {
        0
    }

    fn call(&self, _: Option<u64>) -> Result<Vec<Vec<u8>>, ClientError> {
        Ok(vec![b"dto".to_vec()])
    }

    fn position(&self, _: &[u8]) -> u64 {
        1
    }
}

#[test]
fn pull_in_skips_when_access_suspended() {
    let mut store = InMemoryStore::new();
    let pull = PullIn {
        id: "pull".into(),
        operation: OneRead,
        mapping: IdentityMap,
        content: StatusContent {
            applied: Arc::new(AtomicU32::new(0)),
            reject: false,
        },
        within: Some("login".into()),
    };
    assert_eq!(pull.run(&mut store).unwrap(), 0);
    store.save_access("login", b"c", None, None).unwrap();
    assert_eq!(pull.run(&mut store).unwrap(), 1);
}

#[test]
fn inbox_quarantine_blocks_re_ingest() {
    use kernel::service::interaction::directions::PushIn;
    use kernel::integration::client::operation::Incoming;

    struct Hook;

    impl Incoming for Hook {
        fn route(&self) -> &'static str {
            "/hooks/x"
        }

        fn verify(&self, _: &[u8], _: &[(&str, &str)]) -> Result<String, ClientError> {
            Ok("dup".into())
        }

        fn parse(&self, body: &[u8]) -> Result<Vec<u8>, ClientError> {
            Ok(body.to_vec())
        }
    }

    struct BadMap;

    impl Map for BadMap {
        fn map_in(&self, _: &[u8]) -> Result<Vec<u8>, MappingError> {
            Err(MappingError::new("bad"))
        }

        fn map_out(&self, domain: &[u8]) -> Result<Vec<u8>, MappingError> {
            Ok(domain.to_vec())
        }
    }

    let push = PushIn {
        id: "svc".into(),
        operation: Hook,
        mapping: BadMap,
        content: StatusContent {
            applied: Arc::new(AtomicU32::new(0)),
            reject: false,
        },
    };
    let mut store = InMemoryStore::new();
    assert!(push.receive(&mut store, b"raw", &[]).unwrap());
    push.run(&mut store).unwrap();
    assert!(!push.receive(&mut store, b"raw2", &[]).unwrap());
}