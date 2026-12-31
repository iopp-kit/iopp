//! IOPP kernel: multi-protocol blueprint stack (service · integration · transport).
//!
//! Protocol kits depend on this crate only for shared contracts—no provider-package imports here.

pub mod error;
pub mod failure;
pub mod integration;
pub mod service;
pub mod transport;
pub mod values;

// Legacy crate-root re-exports (prefer layered paths for new code).
pub use error::{ClassifiedError, ErrorKind, ProtocolError, Recovery};
pub use failure::{
    classify_from_protocol_layer, Failure, FailureKind, FailureProjection, IntegrationError,
    Sublayer,
};
pub use service::store::{InMemoryStore, Store};
pub use service::{direction_name, who_starts, Initiation, Phase, Starter, Transmission};
pub use service::{
    direction_enabled, direction_state, derive_idempotency_key, Backoff, Direction,
    DirectionState, Lifecycle, RecoveryAction, RecoveryMachine, RecoveryPolicy, StopReason,
};
pub use transport::{Deadline, Family, Layer, Protocol};
pub use values::{
    per_minute_from_delta, percentile_f32, saturating_delta_u64, IntervalBuffer, RateWindow,
    WallClockCounterSampler, DEFAULT_INTERVAL_RING,
};

pub use integration::{
    parse_next_link, resolve_admit, resolve_incoming, resolve_serve, resolve_status_report, Admit,
    AdmitOp, Announce, AnnounceOp, ClientError, CursorPaginator, Encoding, FormatId, IdentityMap,
    Ingest, Incoming, IncomingOp, IngestOp, LinkHeaderPaginator, Lookup, LookupOp, Map,
    MappingError, OffsetPaginator, OperationId, PageTokenPaginator, PaginatedListConfig,
    PaginationStrategy, Read, ReadOp, Serve, ServeOp, Setup, SetupOp, StatusCheck, StatusCheckOp,
    StatusReport, StatusReportOp, Write, WriteOp,
};
pub use service::interaction::directions::TransferDirection;
pub use service::interaction::phase::{
    establish_self, receive_establish_peer, receive_status_report, receive_terminate_peer,
    renew_self, terminate_self, terminate_self_failed, AnnounceOut, EstablishPeer, EstablishSelf,
    LookupIn, OutboxStatusCheck, StatusCheckIn, StatusReportIn, TerminatePeer, TerminateSelf,
    WriteConfirmOut,
};
pub use service::Access;
pub use service::trigger::{Every, OnDataChange, TriggerError};
pub use service::fusion::{
    compile_time_plan, default_timing_for_build, plan_fusion, BlockReason, FusionConstraints,
    FusionPlan, FusionReport, FusionSeamId, FusionTiming, InteractionProfile, PlanRecommendation,
    ReferenceWorkloadId,
};