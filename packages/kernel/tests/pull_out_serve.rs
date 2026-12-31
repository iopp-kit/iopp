//! Pull-out (`Serve` + `PullOut::serve`) contracts (042).

use kernel::integration::client::operation::Serve;
use kernel::integration::client::ClientError;
use kernel::integration::domain::{Content, ContentError, ServePosition};
use kernel::integration::mapping::IdentityMap;
use kernel::failure::{FailureKind, Sublayer};
use kernel::service::interaction::directions::PullOut;
use kernel::service::store::{InMemoryStore, Store};
use kernel::Phase;

struct MenuContent {
    rows: Vec<(ServePosition, Vec<u8>)>,
}

impl Content for MenuContent {
    fn apply(&self, _payload: &[u8]) -> Result<(), ContentError> {
        Ok(())
    }

    fn outbound_key(&self, payload: &[u8]) -> String {
        format!("k:{}", String::from_utf8_lossy(payload))
    }

    fn serve_since(
        &self,
        after: Option<ServePosition>,
        limit: usize,
    ) -> Result<(Vec<Vec<u8>>, Option<ServePosition>), ContentError> {
        let after = after.unwrap_or(0);
        let mut out = Vec::new();
        let mut next = None;
        for (pos, data) in &self.rows {
            if *pos <= after {
                continue;
            }
            out.push(data.clone());
            next = Some(*pos);
            if out.len() >= limit {
                break;
            }
        }
        Ok((out, next))
    }
}

struct TestServe {
    deny: bool,
    cursor: Option<u64>,
}

impl Serve for TestServe {
    fn route(&self) -> &'static str {
        "/export/contacts"
    }

    fn authorize(&self, _body: &[u8], _headers: &[(&str, &str)]) -> Result<(), ClientError> {
        if self.deny {
            Err(ClientError::unauthenticated("denied"))
        } else {
            Ok(())
        }
    }

    fn overlap(&self) -> u64 {
        1
    }

    fn decode_cursor(
        &self,
        _body: &[u8],
        _headers: &[(&str, &str)],
    ) -> Result<Option<u64>, ClientError> {
        Ok(self.cursor)
    }

    fn page_limit(&self) -> usize {
        10
    }

    fn position(&self, domain_payload: &[u8]) -> u64 {
        domain_payload[0] as u64
    }

    fn build_page(
        &self,
        wire_items: &[Vec<u8>],
        next_cursor: Option<u64>,
    ) -> Result<Vec<u8>, ClientError> {
        let mut page: Vec<u8> = wire_items.iter().flat_map(|w| w.iter().copied()).collect();
        if let Some(n) = next_cursor {
            page.push(n as u8);
        }
        Ok(page)
    }
}

struct InvalidCursorServe;

impl Serve for InvalidCursorServe {
    fn route(&self) -> &'static str {
        "/export/contacts"
    }

    fn authorize(&self, _body: &[u8], _headers: &[(&str, &str)]) -> Result<(), ClientError> {
        Ok(())
    }

    fn overlap(&self) -> u64 {
        0
    }

    fn decode_cursor(
        &self,
        _body: &[u8],
        _headers: &[(&str, &str)],
    ) -> Result<Option<u64>, ClientError> {
        Err(ClientError::bad_data("invalid cursor"))
    }

    fn position(&self, domain_payload: &[u8]) -> u64 {
        domain_payload[0] as u64
    }

    fn build_page(
        &self,
        wire_items: &[Vec<u8>],
        next_cursor: Option<u64>,
    ) -> Result<Vec<u8>, ClientError> {
        let mut page: Vec<u8> = wire_items.iter().flat_map(|w| w.iter().copied()).collect();
        if let Some(n) = next_cursor {
            page.push(n as u8);
        }
        Ok(page)
    }
}

#[test]
fn serve_invalid_cursor_classified_at_transfer() {
    let mut store = InMemoryStore::new();
    let pull = PullOut {
        id: "contacts_pull_out".into(),
        operation: InvalidCursorServe,
        mapping: IdentityMap,
        content: MenuContent { rows: vec![(1, vec![1, b'a'])] },
    };
    let err = pull
        .serve(&mut store, b"", &[])
        .expect_err("cursor decode must fail");
    assert_eq!(err.failure.phase, Phase::Transfer);
    assert_eq!(err.failure.kind, FailureKind::BadData);
    assert_eq!(err.failure.sublayer, Sublayer::Encoding);
    assert!(store.bookmark("contacts_pull_out").is_none());
}

#[test]
fn serve_authorize_failure_skips_bookmark() {
    let mut store = InMemoryStore::new();
    let pull = PullOut {
        id: "contacts_pull_out".into(),
        operation: TestServe {
            deny: true,
            cursor: None,
        },
        mapping: IdentityMap,
        content: MenuContent { rows: vec![] },
    };
    let err = pull
        .serve(&mut store, b"", &[])
        .expect_err("auth must fail");
    assert_eq!(err.failure.kind, FailureKind::Unauthenticated);
    assert_eq!(err.failure.sublayer, Sublayer::Operation);
    assert!(store.bookmark("contacts_pull_out").is_none());
}

#[test]
fn serve_single_page_advances_bookmark() {
    let mut store = InMemoryStore::new();
    let pull = PullOut {
        id: "contacts_pull_out".into(),
        operation: TestServe {
            deny: false,
            cursor: None,
        },
        mapping: IdentityMap,
        content: MenuContent {
            rows: vec![(2, vec![2, b'b']), (3, vec![3, b'c'])],
        },
    };
    let page = pull.serve(&mut store, b"", &[]).expect("serve");
    assert!(!page.is_empty());
    assert_eq!(store.bookmark("contacts_pull_out"), Some(3));
}

#[test]
fn effective_after_applies_overlap_to_peer_cursor() {
    assert_eq!(
        PullOut::<TestServe, IdentityMap, MenuContent>::effective_after(Some(5), None, 2),
        Some(3)
    );
}
