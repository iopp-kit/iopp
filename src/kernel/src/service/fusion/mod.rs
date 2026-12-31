//! Layer fusion planner, timing configuration, and in-process pipeline helpers.

pub mod catalog;
pub mod compile;
pub mod plan;
pub mod pipeline;
pub mod planner;
pub mod profile;
pub mod report;
pub mod suggest;

pub use catalog::{FusionSeam, FusionSeamId, RELIABILITY_BARRIERS};
pub use compile::{assert_compile_time_eligible, build_fusion_report, compile_time_plan, default_timing_for_build};
pub use plan::{
    BlockReason, FoldSuggestion, FusionPlan, PlanRecommendation, SeparatedSeam, StabilityImpact,
    SuggestionKind,
};
pub use pipeline::{
    map_out_with_hops, map_with_hops, mapping_hops_for_plan, wire_for_mapping_fused,
    wire_for_mapping_separated,
};
pub use planner::plan_fusion;
pub use profile::{
    ConstraintError, FusionConstraints, FusionTiming, InteractionProfile,
};
pub use report::{
    EquivalenceSnapshot, FusionReport, ReferenceWorkloadId, WorkloadMetrics,
};
pub use suggest::{optional_gain_suggestions, suggestions_for_seam};