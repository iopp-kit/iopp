//! mDNS discovery contracts. No mdns-sd.

mod error;
mod sans_io;

pub use error::MdnsError;
pub use kernel::transport::Budget;
pub use sans_io::BrowseStep;

/// Default browse budget (`800ms`).
pub type BrowseDeadline = Budget;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PeerRecord {
    pub name: String,
    pub host: String,
    pub port: u16,
    pub txt: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdvertiseSpec {
    pub service_type: String,
    pub instance: String,
    pub hostname: String,
    pub host: String,
    pub port: u16,
    pub txt: Vec<(String, String)>,
    pub addr_auto: bool,
}

pub trait Browse {
    fn browse(&mut self, service_type: &str) -> Result<Vec<PeerRecord>, MdnsError> {
        self.browse_for(service_type, Budget::discovery_browse())
    }

    fn browse_for(
        &mut self,
        service_type: &str,
        timeout: Budget,
    ) -> Result<Vec<PeerRecord>, MdnsError>;
}

pub trait Advertise {
    fn advertise(&mut self, record: &PeerRecord, service_type: &str) -> Result<(), MdnsError> {
        let spec = AdvertiseSpec {
            service_type: service_type.to_string(),
            instance: record.name.clone(),
            hostname: format!("{}.local.", record.name),
            host: record.host.clone(),
            port: record.port,
            txt: record
                .txt
                .iter()
                .filter_map(|line| {
                    line.split_once('=')
                        .map(|(k, v)| (k.to_string(), v.to_string()))
                })
                .collect(),
            addr_auto: record.host.is_empty(),
        };
        self.advertise_spec(&spec).map(|_| ())
    }

    fn advertise_spec(&mut self, spec: &AdvertiseSpec) -> Result<String, MdnsError>;
    fn unregister(&mut self, fullname: &str) -> Result<(), MdnsError>;
    fn stop(&mut self) -> Result<(), MdnsError>;
}

pub const RAOP_SERVICE: &str = "_raop._tcp.local.";
pub const AIRPLAY_SERVICE: &str = "_airplay._tcp.local.";

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    struct StaticBrowse(Vec<PeerRecord>);

    impl Browse for StaticBrowse {
        fn browse_for(
            &mut self,
            _service_type: &str,
            _timeout: Budget,
        ) -> Result<Vec<PeerRecord>, MdnsError> {
            Ok(self.0.clone())
        }
    }

    #[test]
    fn browse_returns_peer_records() {
        let mut browse = StaticBrowse(vec![PeerRecord {
            name: "Room".into(),
            host: "192.168.1.2".into(),
            port: 7000,
            txt: vec![],
        }]);
        let peers = browse.browse(RAOP_SERVICE).unwrap();
        assert_eq!(peers[0].port, 7000);
    }

    #[test]
    fn default_browse_deadline_is_800ms() {
        assert_eq!(
            Budget::discovery_browse().deadline.budget,
            Duration::from_millis(800)
        );
    }
}