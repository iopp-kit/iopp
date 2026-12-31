//! Features 057–061: termination/renew/status ingress, lookup access gating.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::time::Duration;

use kernel::integration::client::operation::{Admit, Setup, StatusReport};
use kernel::integration::client::ClientError;
use kernel::integration::domain::{Content, ContentError};
use kernel::integration::mapping::IdentityMap;
use kernel::service::interaction::phase::{
    establish_self, receive_establish_peer, receive_status_report, receive_terminate_peer,
    renew_self, terminate_self, terminate_self_failed, EstablishPeer, EstablishSelf,
    LookupIn, StatusReportIn, TerminatePeer, TerminateSelf,
};
use kernel::service::store::{AccessEndReason, InMemoryStore};
use kernel::{Lookup, Phase, Store};

struct RouteAdmit;

impl Admit for RouteAdmit {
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
        Ok((b"sess".to_vec(), None))
    }

    fn end(&self, _: &[u8]) -> Result<(), ClientError> {
        Ok(())
    }
}

#[derive(Clone)]
struct CountingSetup {
    renews: Arc<AtomicU32>,
}

impl Setup for CountingSetup {
    fn renew_before(&self) -> Duration {
        Duration::from_secs(60)
    }

    fn call(&self) -> Result<(Vec<u8>, Option<std::time::SystemTime>), ClientError> {
        Ok((b"tok".to_vec(), Some(
            std::time::SystemTime::UNIX_EPOCH + Duration::from_secs(30),
        )))
    }

    fn renew(&self, _: &[u8]) -> Result<Option<(Vec<u8>, Option<std::time::SystemTime>)>, ClientError> {
        self.renews.fetch_add(1, Ordering::SeqCst);
        Ok(Some((
            b"tok2".to_vec(),
            Some(std::time::SystemTime::UNIX_EPOCH + Duration::from_secs(120)),
        )))
    }
}

#[derive(Clone)]
struct EndCount(Arc<AtomicU32>);

impl Setup for EndCount {
    fn renew_before(&self) -> Duration {
        Duration::MAX
    }

    fn call(&self) -> Result<(Vec<u8>, Option<std::time::SystemTime>), ClientError> {
        Ok((b"t".to_vec(), None))
    }

    fn end(&self, _: &[u8]) -> Result<(), ClientError> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }
}

#[test]
fn termination_ingress_dispatches_self_peer_and_failed() {
    let ended = Arc::new(AtomicU32::new(0));
    let mut store = InMemoryStore::new();
    let login_access = kernel::service::Access {
        id: "login".into(),
        operation: EndCount(Arc::clone(&ended)),
        within: None,
    };
    let self_table = [(
        "login",
        TerminateSelf {
            access: login_access.clone(),
        },
    )];
    establish_self(
        &mut store,
        "login",
        &[(
            "login",
            EstablishSelf {
                access: login_access,
            },
        )],
    )
    .unwrap();
    assert!(store.access_active("login"));
    terminate_self(
        &mut store,
        "login",
        AccessEndReason::Self_,
        &self_table,
    )
    .unwrap();
    assert_eq!(ended.load(Ordering::SeqCst), 1);
    assert!(!store.access_active("login"));

    let mut store2 = InMemoryStore::new();
    receive_establish_peer(
        &mut store2,
        "/hooks/admit",
        b"{}",
        &[],
        &[(
            "/hooks/admit",
            EstablishPeer {
                access: kernel::service::Access {
                    id: "peer_sess".into(),
                    operation: RouteAdmit,
                    within: None,
                },
            },
        )],
    )
    .unwrap();
    let peer_table = [(
        "/hooks/admit",
        TerminatePeer {
            access: kernel::service::Access {
                id: "peer_sess".into(),
                operation: RouteAdmit,
                within: None,
            },
        },
    )];
    receive_terminate_peer(
        &mut store2,
        "/hooks/admit",
        AccessEndReason::Peer,
        &peer_table,
    )
    .unwrap();
    assert!(!store2.access_active("peer_sess"));

    let mut store3 = InMemoryStore::new();
    let failed_access = kernel::service::Access {
        id: "login".into(),
        operation: EndCount(Arc::new(AtomicU32::new(0))),
        within: None,
    };
    let failed_table = [(
        "login",
        TerminateSelf {
            access: failed_access.clone(),
        },
    )];
    establish_self(
        &mut store3,
        "login",
        &[(
            "login",
            EstablishSelf {
                access: failed_access,
            },
        )],
    )
    .unwrap();
    terminate_self_failed(&mut store3, "login", &failed_table).unwrap();
    assert!(!store3.access_active("login"));
}

#[test]
fn renew_self_dispatches_by_access_id() {
    let renews = Arc::new(AtomicU32::new(0));
    let mut store = InMemoryStore::new();
    store.set_now(std::time::SystemTime::UNIX_EPOCH);
    let table = [(
        "login",
        EstablishSelf {
            access: kernel::service::Access {
                id: "login".into(),
                operation: CountingSetup {
                    renews: Arc::clone(&renews),
                },
                within: None,
            },
        },
    )];
    establish_self(&mut store, "login", &table).unwrap();
    renew_self(&mut store, "login", &table).unwrap();
    assert_eq!(renews.load(Ordering::SeqCst), 1);
}

struct RouteReport;

impl StatusReport for RouteReport {
    fn route(&self) -> &'static str {
        "/hooks/status"
    }

    fn verify(&self, _: &[u8], _: &[(&str, &str)]) -> Result<String, ClientError> {
        Ok("id".into())
    }

    fn parse(&self, body: &[u8]) -> Result<Vec<u8>, ClientError> {
        Ok(body.to_vec())
    }
}

#[derive(Clone)]
struct StatusApplier(Arc<AtomicU32>);

impl Content for StatusApplier {
    fn apply(&self, _: &[u8]) -> Result<(), ContentError> {
        Ok(())
    }

    fn outbound_key(&self, _: &[u8]) -> String {
        "k".into()
    }

    fn apply_status(&self, _: &[u8]) -> Result<(), ContentError> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }
}

#[test]
fn receive_status_report_dispatches_by_route() {
    let applied = Arc::new(AtomicU32::new(0));
    let table = [(
        "/hooks/status",
        StatusReportIn {
            id: "jobs".into(),
            operation: RouteReport,
            mapping: IdentityMap,
            content: StatusApplier(Arc::clone(&applied)),
        },
    )];
    receive_status_report("/hooks/status", b"ok", &[], &table).unwrap();
    assert_eq!(applied.load(Ordering::SeqCst), 1);
    let err = receive_status_report("/other", b"ok", &[], &table).unwrap_err();
    assert_eq!(err.failure.phase, Phase::Confirmation);
}

struct OnePageLookup;

impl Lookup for OnePageLookup {
    fn overlap(&self) -> u64 {
        0
    }

    fn call(&self, _: Option<u64>) -> Result<Vec<Vec<u8>>, ClientError> {
        Ok(vec![b"\x01".to_vec()])
    }

    fn position(&self, _: &[u8]) -> u64 {
        1
    }
}

#[derive(Clone)]
struct DiscApplier(Arc<AtomicU32>);

impl Content for DiscApplier {
    fn apply(&self, _: &[u8]) -> Result<(), ContentError> {
        Ok(())
    }

    fn outbound_key(&self, _: &[u8]) -> String {
        "k".into()
    }

    fn record_discovery(&self, _: &[u8]) -> Result<(), ContentError> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }
}

#[test]
fn lookup_in_skips_when_access_inactive() {
    let applied = Arc::new(AtomicU32::new(0));
    let lookup = LookupIn {
        id: "browse".into(),
        operation: OnePageLookup,
        mapping: IdentityMap,
        content: DiscApplier(Arc::clone(&applied)),
        within: Some("login".into()),
    };
    let mut store = InMemoryStore::new();
    assert_eq!(lookup.run(&mut store).unwrap(), 0);
    store.save_access("login", b"c", None, None).unwrap();
    assert_eq!(lookup.run(&mut store).unwrap(), 1);
}