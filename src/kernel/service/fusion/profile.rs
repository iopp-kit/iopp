//! Interaction profile and fusion constraints.

use core::fmt;

use crate::service::gating::Direction;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FusionTiming {
    #[default]
    Separated,
    CompileTime,
    ExecutionTime,
}

impl FusionTiming {
    pub fn is_fused(self) -> bool {
        matches!(self, FusionTiming::CompileTime | FusionTiming::ExecutionTime)
    }
}

impl fmt::Display for FusionTiming {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FusionTiming::Separated => f.write_str("separated"),
            FusionTiming::CompileTime => f.write_str("compile_time"),
            FusionTiming::ExecutionTime => f.write_str("execution_time"),
        }
    }
}

/// Provider-declared interaction shape; planner does not parse source.
#[derive(Debug, Clone)]
pub struct InteractionProfile {
    pub interaction_id: String,
    pub direction: Direction,
    pub in_process: bool,
    pub mapping_pure: bool,
    pub domain_isolated: bool,
    pub encoding_in_process: bool,
    pub copy_elision: bool,
    pub content_type: Option<String>,
    pub preserves_service_hierarchy: bool,
}

impl InteractionProfile {
    pub fn in_process_eligible(&self) -> bool {
        self.in_process
    }
}

#[derive(Debug, Clone)]
pub struct FusionConstraints {
    pub timing: FusionTiming,
    pub in_process: bool,
    pub reliability_override: bool,
    pub tradeoff_documented: bool,
    /// When set, rejects combined compile-time + execution-time intent.
    pub ambiguous_timing: bool,
}

impl Default for FusionConstraints {
    fn default() -> Self {
        Self {
            timing: FusionTiming::Separated,
            in_process: true,
            reliability_override: false,
            tradeoff_documented: false,
            ambiguous_timing: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConstraintError {
    AmbiguousTiming,
    OverrideWithoutTradeoff,
}

impl FusionConstraints {
    pub fn validate(&self) -> Result<(), ConstraintError> {
        if self.ambiguous_timing {
            return Err(ConstraintError::AmbiguousTiming);
        }
        if self.reliability_override && !self.tradeoff_documented {
            return Err(ConstraintError::OverrideWithoutTradeoff);
        }
        Ok(())
    }
}