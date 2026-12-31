mod fusion_harness;

use fusion_harness::eligible_profile;
use kernel::service::fusion::{
    compile_time_plan, default_timing_for_build, plan_fusion, BlockReason, FusionConstraints,
    FusionTiming,
};

#[test]
fn default_constraints_are_separated() {
    let plan = plan_fusion(&eligible_profile("t"), &FusionConstraints::default());
    assert_eq!(plan.timing, FusionTiming::Separated);
}

#[test]
fn ambiguous_combined_timing_is_rejected() {
    let mut c = FusionConstraints::default();
    c.ambiguous_timing = true;
    let plan = plan_fusion(&eligible_profile("t"), &c);
    assert_eq!(plan.config_error, Some(BlockReason::AmbiguousTiming));
    assert_eq!(plan.timing, FusionTiming::Separated);
}

#[test]
fn execution_time_plan_is_inspectable_without_rebuild() {
    let mut c = FusionConstraints::default();
    c.timing = FusionTiming::ExecutionTime;
    let plan = plan_fusion(&eligible_profile("t"), &c);
    let text = plan.to_string();
    assert!(text.contains("execution_time"));
    assert!(text.contains("mapping_client_encoding"));
}

#[test]
fn compile_time_plan_from_profile() {
    let plan = compile_time_plan(&eligible_profile("t"));
    assert_eq!(plan.timing, FusionTiming::CompileTime);
}

#[test]
fn override_without_tradeoff_is_configuration_error() {
    let mut c = FusionConstraints::default();
    c.timing = FusionTiming::ExecutionTime;
    c.reliability_override = true;
    c.tradeoff_documented = false;
    let plan = plan_fusion(&eligible_profile("t"), &c);
    assert_eq!(
        plan.config_error,
        Some(BlockReason::OverrideWithoutTradeoff)
    );
}

#[test]
fn default_build_timing_follows_feature_flag() {
    let timing = default_timing_for_build();
    if cfg!(feature = "fusion_compile_time") {
        assert_eq!(timing, FusionTiming::CompileTime);
    } else {
        assert_eq!(timing, FusionTiming::Separated);
    }
}