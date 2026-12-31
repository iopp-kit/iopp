//! Transport layer: location, connection, security, framing, multiplexing.

pub mod budget;
pub mod connection;
pub mod deadline;
pub mod failure;
pub mod framing;
pub mod kit_error;
pub mod location;
pub mod multiplexing;
pub mod phase;
pub mod profile;
pub mod protocol;
pub mod sans_io;
pub mod security;
pub mod vocabulary;
pub mod wire_fault;

pub use budget::Budget;
pub use deadline::Deadline;
pub use kit_error::{platform_wire_failure, wire_fault_phase, TransportKitError};
pub use profile::{HTTPS_BUNDLED, RTP_UDP};
pub use protocol::{Family, Layer, Protocol};
pub use sans_io::{fail_timeout, wake_only, SansIoStep, StepContext, StepEvent, StepOutput};
pub use phase::{is_transport_phase, transport_phases, TransportPhase};
pub use vocabulary::{
    Address, ChannelId, Credentials, FramingRules, PeerName, SublayerMode, TransportProfile,
    TransportSublayer,
};
pub use wire_fault::WireFault;