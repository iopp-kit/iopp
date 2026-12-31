//! Compile-time fusion timing helpers.

use super::plan::FusionPlan;
use super::profile::{FusionConstraints, FusionTiming, InteractionProfile};
use super::planner::plan_fusion;
use super::report::FusionReport;

/// Effective timing when the `fusion_compile_time` feature is enabled.
pub fn default_timing_for_build() -> FusionTiming {
    if cfg!(feature = "fusion_compile_time") {
        FusionTiming::CompileTime
    } else {
        FusionTiming::Separated
    }
}

/// Build-time plan: same eligibility checks as execution-time planning.
pub fn compile_time_plan(profile: &InteractionProfile) -> FusionPlan {
    let mut constraints = FusionConstraints::default();
    constraints.timing = FusionTiming::CompileTime;
    plan_fusion(profile, &constraints)
}

/// Refuse ineligible compile-time folds at build (call from provider build scripts or tests).
pub fn assert_compile_time_eligible(plan: &FusionPlan) {
    if plan.timing == FusionTiming::CompileTime
        && plan.recommendation != super::plan::PlanRecommendation::UseFused
        && plan.config_error.is_none()
    {
        panic!(
            "compile-time fusion requested but no eligible seams: {:?}",
            plan.separated
        );
    }
}

pub fn build_fusion_report(plan: FusionPlan, equivalence_passed: bool) -> FusionReport {
    FusionReport {
        plan,
        equivalence_passed,
        metrics: Vec::new(),
        recommend_separated: !equivalence_passed,
    }
}