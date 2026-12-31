//! Service layer: trigger, interaction, access, store.

pub mod access;
pub mod backoff;
pub mod clock;
pub mod failure;
pub mod fusion;
pub mod gating;
pub mod interaction;
pub mod recovery;
pub mod store;
pub mod trigger;

pub use access::Access;
pub use backoff::Backoff;
pub use clock::Clock;
pub use interaction::{
    direction_name, who_starts, Initiation, Phase, PullIn, PullOut, PushIn, PushOut, Starter,
    Transmission,
};
pub use gating::{
    direction_enabled, direction_state, Direction, DirectionState, Lifecycle,
};
pub use recovery::{RecoveryAction, RecoveryMachine, RecoveryPolicy, StopReason};
pub use store::derive_idempotency_key;
pub use fusion::{
    plan_fusion, FusionConstraints, FusionPlan, FusionReport, FusionTiming, InteractionProfile,
};
pub use trigger::{Every, OnDataChange, TriggerError};