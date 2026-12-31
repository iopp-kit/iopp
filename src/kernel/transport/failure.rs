//! Transport-layer blueprint failures.
//!
//! Do **not** emit transport failures with `phase = confirmation` (see
//! `specs/kernel/037-transport-five-sublayers/contracts/transport-failure.md`).

pub use crate::failure::{Failure, FailureKind, IntegrationError, Sublayer};