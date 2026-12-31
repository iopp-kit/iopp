use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

use kernel::{
    Announce, AnnounceOut, ClientError, IdentityMap, IntegrationError, Lookup, LookupIn, Map,
    MappingError, Phase, StatusCheck, StatusCheckIn, StatusReport, StatusReportIn, Store, Sublayer,
};
use kernel::integration::domain::{Content, ContentError};
use kernel::InMemoryStore;

struct BrowseLookup {
    pages: Vec<Vec<u8>>,
}

impl Lookup for BrowseLookup {
    fn overlap(&self) -> u64 {
        1
    }

    fn call(&self, since: Option<u64>) -> Result<Vec<Vec<u8>>, ClientError> {
        let start = since.unwrap_or(0) as usize;
        Ok(self.pages.iter().skip(start).cloned().collect())
    }

    fn position(&self, dto: &[u8]) -> u64 {
        dto.first().copied().unwrap_or(0) as u64
    }
}

struct RecordingDiscovery {
    pub count: Arc<AtomicU32>,
}

impl Content for RecordingDiscovery {
    fn apply(&self, _: &[u8]) -> Result<(), ContentError> {
        Ok(())
    }

    fn outbound_key(&self, _: &[u8]) -> String {
        "k".into()
    }

    fn record_discovery(&self, payload: &[u8]) -> Result<(), ContentError> {
        self.count.fetch_add(1, Ordering::SeqCst);
        assert_eq!(payload, b"\x01");
        Ok(())
    }
}

#[test]
fn lookup_in_classifies_at_discovery_phase() {
    let lookup = LookupIn {
        id: "speakers".into(),
        operation: BrowseLookup {
            pages: vec![vec![1u8]],
        },
        mapping: IdentityMap,
        content: RecordingDiscovery {
            count: Arc::new(AtomicU32::new(0)),
        },
        within: None,
    };
    let mut store = InMemoryStore::new();
    assert_eq!(lookup.run(&mut store).unwrap(), 1);
    assert_eq!(store.bookmark("speakers"), Some(1));
}

struct FailLookup;

impl Lookup for FailLookup {
    fn overlap(&self) -> u64 {
        0
    }

    fn call(&self, _: Option<u64>) -> Result<Vec<Vec<u8>>, ClientError> {
        Err(ClientError::Timeout {
            message: "browse".into(),
        })
    }

    fn position(&self, _: &[u8]) -> u64 {
        0
    }
}

#[test]
fn lookup_hook_failure_uses_discovery_phase() {
    let lookup = LookupIn {
        id: "x".into(),
        operation: FailLookup,
        mapping: IdentityMap,
        content: RecordingDiscovery {
            count: Arc::new(AtomicU32::new(0)),
        },
        within: None,
    };
    let mut store = InMemoryStore::new();
    let err = lookup.run(&mut store).unwrap_err();
    assert_eq!(err.failure.phase, Phase::Discovery);
    assert_eq!(err.failure.sublayer, Sublayer::Operation);
}

struct EchoAnnounce {
    pub last: Arc<std::sync::Mutex<Option<Vec<u8>>>>,
}

impl Announce for EchoAnnounce {
    fn call(&self, wire: &[u8]) -> Result<(), ClientError> {
        *self.last.lock().unwrap() = Some(wire.to_vec());
        Ok(())
    }
}

#[test]
fn announce_out_maps_and_publishes() {
    let last = Arc::new(std::sync::Mutex::new(None));
    let announce = AnnounceOut {
        id: "remote_name".into(),
        operation: EchoAnnounce {
            last: Arc::clone(&last),
        },
        mapping: IdentityMap,
    };
    announce.announce(b"catalog").unwrap();
    assert_eq!(last.lock().unwrap().as_deref(), Some(b"catalog".as_ref()));
}

struct StatusOk;

impl StatusCheck for StatusOk {
    fn call(&self, target: &str) -> Result<Vec<u8>, ClientError> {
        Ok(format!("status:{target}").into_bytes())
    }
}

struct RecordingStatus {
    pub count: Arc<AtomicU32>,
    pub expected: &'static [u8],
}

impl Content for RecordingStatus {
    fn apply(&self, _: &[u8]) -> Result<(), ContentError> {
        Ok(())
    }

    fn outbound_key(&self, _: &[u8]) -> String {
        "k".into()
    }

    fn apply_status(&self, payload: &[u8]) -> Result<(), ContentError> {
        self.count.fetch_add(1, Ordering::SeqCst);
        assert_eq!(payload, self.expected);
        Ok(())
    }
}

#[test]
fn status_check_in_applies_confirmation() {
    let check = StatusCheckIn {
        id: "jobs".into(),
        operation: StatusOk,
        mapping: IdentityMap,
        content: RecordingStatus {
            count: Arc::new(AtomicU32::new(0)),
            expected: b"status:job-9",
        },
    };
    check.check("job-9").unwrap();
}

struct HeartbeatReport;

impl StatusReport for HeartbeatReport {
    fn route(&self) -> &'static str {
        "/hooks/heartbeat"
    }

    fn verify(&self, _: &[u8], _: &[(&str, &str)]) -> Result<String, ClientError> {
        Ok("msg-1".into())
    }

    fn parse(&self, body: &[u8]) -> Result<Vec<u8>, ClientError> {
        Ok(body.to_vec())
    }
}

#[test]
fn status_report_receive_uses_confirmation_phase() {
    let report = StatusReportIn {
        id: "hb".into(),
        operation: HeartbeatReport,
        mapping: IdentityMap,
        content: RecordingStatus {
            count: Arc::new(AtomicU32::new(0)),
            expected: b"alive",
        },
    };
    report.receive(b"alive", &[]).unwrap();
}

#[test]
fn lookup_in_mapping_failure_stays_discovery() {
    struct RejectMap;
    impl Map for RejectMap {
        fn map_in(&self, _: &[u8]) -> Result<Vec<u8>, MappingError> {
            Err(MappingError::new("bad"))
        }
        fn map_out(&self, _: &[u8]) -> Result<Vec<u8>, MappingError> {
            Ok(vec![])
        }
    }
    let lookup = LookupIn {
        id: "x".into(),
        operation: BrowseLookup {
            pages: vec![vec![1u8]],
        },
        mapping: RejectMap,
        content: RecordingDiscovery {
            count: Arc::new(AtomicU32::new(0)),
        },
        within: None,
    };
    let mut store = InMemoryStore::new();
    let err: IntegrationError = lookup.run(&mut store).unwrap_err();
    assert_eq!(err.failure.phase, Phase::Discovery);
    assert_eq!(err.failure.sublayer, Sublayer::Mapping);
}