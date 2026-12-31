//! Named fusion seams and reliability barriers (contracts/seam-catalog.md).

use core::fmt;

/// Stable seam identifiers from the v1 catalog.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum FusionSeamId {
    MappingClientEncoding,
    ServiceClient,
    ClientTransport,
    MappingDomainApply,
}

impl FusionSeamId {
    pub const ALL: [FusionSeamId; 4] = [
        FusionSeamId::MappingClientEncoding,
        FusionSeamId::ServiceClient,
        FusionSeamId::ClientTransport,
        FusionSeamId::MappingDomainApply,
    ];

    pub fn id_str(self) -> &'static str {
        match self {
            FusionSeamId::MappingClientEncoding => "mapping_client_encoding",
            FusionSeamId::ServiceClient => "service_client",
            FusionSeamId::ClientTransport => "client_transport",
            FusionSeamId::MappingDomainApply => "mapping_domain_apply",
        }
    }

    pub fn reliability_critical(self) -> bool {
        matches!(self, FusionSeamId::MappingDomainApply)
    }
}

impl fmt::Display for FusionSeamId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.id_str())
    }
}

#[derive(Debug, Clone)]
pub struct FusionSeam {
    pub id: FusionSeamId,
    pub from_part: &'static str,
    pub to_part: &'static str,
    pub reliability_critical: bool,
    pub prerequisites: &'static [&'static str],
}

pub fn catalog() -> &'static [FusionSeam] {
    static SEAMS: [FusionSeam; 4] = [
        FusionSeam {
            id: FusionSeamId::MappingClientEncoding,
            from_part: "integration/mapping",
            to_part: "integration/client encoding",
            reliability_critical: false,
            prerequisites: &["in_process", "mapping_pure", "encoding_in_process"],
        },
        FusionSeam {
            id: FusionSeamId::ServiceClient,
            from_part: "service/interaction",
            to_part: "integration/client",
            reliability_critical: false,
            prerequisites: &["in_process", "service_hierarchy"],
        },
        FusionSeam {
            id: FusionSeamId::ClientTransport,
            from_part: "integration/client",
            to_part: "transport entry",
            reliability_critical: false,
            prerequisites: &["in_process"],
        },
        FusionSeam {
            id: FusionSeamId::MappingDomainApply,
            from_part: "integration/mapping",
            to_part: "integration/domain apply",
            reliability_critical: true,
            prerequisites: &[],
        },
    ];
    &SEAMS
}

/// Observable barriers that remain explicit even when adjacent seams fold.
pub const RELIABILITY_BARRIERS: &[&str] = &[
    "access_within / inactive skip",
    "push-in verify + durable inbox insert",
    "outbox enqueue before peer send",
    "store transaction (apply + bookmark / inbox-outbox disposition)",
    "quarantine transitions",
    "failure classification (mapping, domain, operation, store, transport)",
];