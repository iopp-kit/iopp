//! Reference provider slice: login + pull in + push in ingest + push out (SC-003).
//!
//! Run: `cargo run -p kernel --example contacts_provider_slice`

use std::time::Duration;

use kernel::integration::client::operation::OperationId;
use kernel::integration::client::{ClientError, FormatId, IncomingOp, ReadOp, SetupOp, WriteOp};
use kernel::integration::client::{Incoming, Read, Setup, Write};
use kernel::integration::domain::{Content, ContentError};
use kernel::integration::mapping::{Map, MappingError};
use kernel::service::gating::Direction;
use kernel::service::interaction::directions::{PullIn, PushIn, PushOut};
use kernel::service::store::InMemoryStore;
use kernel::service::Access;
use kernel::{plan_fusion, FusionConstraints, FusionTiming, InteractionProfile};

struct Login;

impl Setup for Login {
    fn renew_before(&self) -> Duration {
        Duration::from_secs(60)
    }

    fn call(&self) -> Result<(Vec<u8>, Option<std::time::SystemTime>), ClientError> {
        Ok((b"token".to_vec(), None))
    }
}

struct ListChanged;

impl Read for ListChanged {
    fn overlap(&self) -> u64 {
        0
    }

    fn call(&self, _since: Option<u64>) -> Result<Vec<Vec<u8>>, ClientError> {
        Ok(vec![b"{\"id\":1}".to_vec()])
    }

    fn position(&self, _: &[u8]) -> u64 {
        1
    }
}

struct WebhookIngest;

impl Incoming for WebhookIngest {
    fn route(&self) -> &'static str {
        "/hooks/contacts"
    }

    fn verify(&self, _: &[u8], _: &[(&str, &str)]) -> Result<String, ClientError> {
        Ok("evt-1".into())
    }

    fn parse(&self, body: &[u8]) -> Result<Vec<u8>, ClientError> {
        Ok(body.to_vec())
    }
}

struct Upsert;

impl Write for Upsert {
    fn key_lifetime(&self) -> Duration {
        Duration::from_secs(86_400)
    }

    fn call(&self, _: &[u8], key: &str) -> Result<Vec<u8>, ClientError> {
        Ok(format!("reply:{key}").into_bytes())
    }
}

/// Inbound: prefix peer JSON as domain bytes; outbound: strip prefix before `Write`.
struct ContactsMap;

impl Map for ContactsMap {
    fn map_in(&self, wire: &[u8]) -> Result<Vec<u8>, MappingError> {
        let mut out = b"domain:".to_vec();
        out.extend_from_slice(wire);
        Ok(out)
    }

    fn map_out(&self, domain: &[u8]) -> Result<Vec<u8>, MappingError> {
        domain
            .strip_prefix(b"domain:")
            .map(|rest| rest.to_vec())
            .ok_or_else(|| MappingError::new("contacts payload not domain-shaped"))
    }
}

struct Contacts;

impl Content for Contacts {
    fn apply(&self, _: &[u8]) -> Result<(), ContentError> {
        Ok(())
    }

    fn outbound_key(&self, payload: &[u8]) -> String {
        format!("c:{}", String::from_utf8_lossy(payload))
    }
}

fn main() {
    let login = SetupOp::new(OperationId::new("login"), Login).with_encoding(FormatId::JSON);
    let read = ReadOp::new(OperationId::new("contacts_list_changed"), ListChanged);
    let ingest = IncomingOp::new(OperationId::new("contacts_webhook"), "/hooks/contacts", WebhookIngest);
    let write = WriteOp::new(OperationId::new("contacts_upsert"), Upsert);

    let mut store = InMemoryStore::new();
    let access = Access {
        id: "login".into(),
        operation: login,
        within: None,
    };
    access.ensure(&mut store).expect("login");

    let pull = PullIn {
        id: "contacts_pull_in".into(),
        operation: read,
        mapping: ContactsMap,
        content: Contacts,
        within: None,
    };
    let profile = InteractionProfile {
        interaction_id: "contacts_pull_in".into(),
        direction: Direction::Pull,
        in_process: true,
        mapping_pure: true,
        domain_isolated: true,
        encoding_in_process: true,
        copy_elision: true,
        content_type: Some("contacts".into()),
        preserves_service_hierarchy: true,
    };
    let fused_plan = plan_fusion(
        &profile,
        &FusionConstraints {
            timing: FusionTiming::ExecutionTime,
            ..FusionConstraints::default()
        },
    );
    println!("fusion plan:\n{fused_plan}");

    let pushed = pull
        .run_with_plan(&mut store, &fused_plan)
        .expect("pull");
    println!("pull in applied {pushed} row(s)");

    let push_in = PushIn {
        id: "contacts_push_in".into(),
        operation: ingest,
        mapping: ContactsMap,
        content: Contacts,
    };
    push_in.receive(&mut store, b"{}", &[]).expect("receive");
    let ingested = push_in.run(&mut store).expect("ingest run");
    println!("push in processed {ingested} row(s)");

    let push_out = PushOut {
        id: "contacts_push_out".into(),
        operation: write,
        mapping: ContactsMap,
        content: Contacts,
        within: Some("login".into()),
    };
    push_out.enqueue(&mut store, b"domain:{\"id\":1}");
    let sent = push_out.run(&mut store, Duration::from_secs(30)).expect("push out");
    println!("push out attempted {sent} row(s)");
}