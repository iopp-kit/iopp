//! Integration layer mapping + domain contracts (FR-009).

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::time::Duration;

use kernel::failure::{FailureKind, Sublayer};
use kernel::integration::client::operation::{Incoming, Write};
use kernel::integration::client::ClientError;
use kernel::integration::domain::{Content, ContentError};
use kernel::integration::mapping::{Map, MappingError};
use kernel::service::interaction::directions::{PullIn, PushIn, PushOut};
use kernel::integration::client::operation::Read;
use kernel::integration::mapping::IdentityMap;
use kernel::service::store::InMemoryStore;
use kernel::Store;
use kernel::Phase;

#[test]
fn mapping_error_projects_to_mapping_sublayer() {
    let err = MappingError::new("invalid shape").into_integration_error(Phase::Transfer);
    assert_eq!(err.failure.sublayer, Sublayer::Mapping);
    assert_eq!(err.failure.kind, FailureKind::BadData);
}

#[test]
fn domain_error_projects_to_domain_sublayer() {
    let err = ContentError::new("policy reject").into_integration_error(Phase::Transfer);
    assert_eq!(err.failure.sublayer, Sublayer::Domain);
    assert_eq!(err.failure.kind, FailureKind::BadData);
}

struct PrefixMap;

impl Map for PrefixMap {
    fn map_in(&self, wire: &[u8]) -> Result<Vec<u8>, MappingError> {
        let mut out = b"d:".to_vec();
        out.extend_from_slice(wire);
        Ok(out)
    }

    fn map_out(&self, domain: &[u8]) -> Result<Vec<u8>, MappingError> {
        domain
            .strip_prefix(b"d:")
            .map(|rest| rest.to_vec())
            .ok_or_else(|| MappingError::new("not domain bytes"))
    }
}

#[test]
fn mapping_is_deterministic() {
    let map = PrefixMap;
    let wire = b"x";
    assert_eq!(map.map_in(wire).unwrap(), map.map_in(wire).unwrap());
}

struct ApplyReject;

impl Content for ApplyReject {
    fn apply(&self, _payload: &[u8]) -> Result<(), ContentError> {
        Err(ContentError::new("reject apply"))
    }

    fn outbound_key(&self, _: &[u8]) -> String {
        "k".into()
    }
}

struct ParsePass;

impl Incoming for ParsePass {
    fn route(&self) -> &'static str {
        "/hooks/x"
    }

    fn verify(&self, _: &[u8], _: &[(&str, &str)]) -> Result<String, ClientError> {
        Ok("m1".into())
    }

    fn parse(&self, body: &[u8]) -> Result<Vec<u8>, ClientError> {
        Ok(body.to_vec())
    }
}

struct FailInMap;

impl Map for FailInMap {
    fn map_in(&self, _: &[u8]) -> Result<Vec<u8>, MappingError> {
        Err(MappingError::new("bad field"))
    }

    fn map_out(&self, domain: &[u8]) -> Result<Vec<u8>, MappingError> {
        Ok(domain.to_vec())
    }
}

#[test]
fn push_in_quarantines_on_mapping_failure() {
    let mut store = InMemoryStore::new();
    let push = PushIn {
        id: "pi".into(),
        operation: ParsePass,
        mapping: FailInMap,
        content: ApplyReject,
    };
    push.receive(&mut store, b"{}", &[]).unwrap();
    let processed = push.run(&mut store).unwrap();
    assert_eq!(processed, 1);
    let rows = store.claim_inbox("pi", 8);
    assert!(rows.is_empty());
}

struct PullRead;

impl Read for PullRead {
    fn overlap(&self) -> u64 {
        0
    }

    fn call(&self, _since: Option<u64>) -> Result<Vec<Vec<u8>>, ClientError> {
        Ok(vec![b"wire".to_vec()])
    }

    fn position(&self, _: &[u8]) -> u64 {
        1
    }
}

#[test]
fn pull_in_apply_failure_is_domain_classified() {
    let pull = PullIn {
        id: "pull".into(),
        operation: PullRead,
        mapping: IdentityMap,
        content: ApplyReject,
        within: None,
    };
    let mut store = InMemoryStore::new();
    let err = pull.run(&mut store).expect_err("apply fails");
    assert_eq!(err.failure.sublayer, Sublayer::Domain);
}

#[derive(Clone)]
struct ConfirmingContent {
    pub confirmed: Arc<AtomicU32>,
}

impl Content for ConfirmingContent {
    fn apply(&self, _: &[u8]) -> Result<(), ContentError> {
        Ok(())
    }

    fn outbound_key(&self, payload: &[u8]) -> String {
        format!("ok:{}", String::from_utf8_lossy(payload))
    }

    fn confirm(&self, _reply: &[u8]) -> Result<(), ContentError> {
        self.confirmed.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }
}

struct WriteOk;

impl Write for WriteOk {
    fn key_lifetime(&self) -> Duration {
        Duration::from_secs(3600)
    }

    fn call(&self, _: &[u8], key: &str) -> Result<Vec<u8>, ClientError> {
        Ok(format!("reply:{key}").into_bytes())
    }
}

#[test]
fn push_out_enqueue_uses_outbound_key_and_confirm_runs() {
    let confirmed = Arc::new(AtomicU32::new(0));
    let content = ConfirmingContent {
        confirmed: Arc::clone(&confirmed),
    };
    let push = PushOut {
        id: "po".into(),
        operation: WriteOk,
        mapping: PrefixMap,
        content: content.clone(),
        within: None,
    };
    let confirm = kernel::service::interaction::phase::WriteConfirmOut {
        id: "po".into(),
        content,
    };
    let mut store = InMemoryStore::new();
    push.enqueue(&mut store, b"d:payload");
    assert_eq!(push.run(&mut store, Duration::from_secs(30)).unwrap(), 1);
    assert_eq!(confirmed.load(Ordering::SeqCst), 0);
    assert_eq!(confirm.run(&mut store, Duration::from_secs(30)).unwrap(), 1);
    assert_eq!(confirmed.load(Ordering::SeqCst), 1);
}

#[test]
fn shared_map_and_content_wired_on_three_transfers() {
    let confirmed = Arc::new(AtomicU32::new(0));
    let content = ConfirmingContent {
        confirmed: Arc::clone(&confirmed),
    };
    let _pull: PullIn<PullRead, PrefixMap, ConfirmingContent> = PullIn {
        id: "a".into(),
        operation: PullRead,
        mapping: PrefixMap,
        content: ConfirmingContent {
            confirmed: Arc::clone(&confirmed),
        },
        within: None,
    };
    let _push_in: PushIn<ParsePass, PrefixMap, ConfirmingContent> = PushIn {
        id: "b".into(),
        operation: ParsePass,
        mapping: PrefixMap,
        content: ConfirmingContent {
            confirmed: Arc::clone(&confirmed),
        },
    };
    let _push_out: PushOut<WriteOk, PrefixMap, ConfirmingContent> = PushOut {
        id: "c".into(),
        operation: WriteOk,
        mapping: PrefixMap,
        content,
        within: None,
    };
}