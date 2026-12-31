mod fusion_harness;

use fusion_harness::eligible_profile;
use kernel::service::fusion::{
    catalog::FusionSeamId, plan_fusion, BlockReason, FusionConstraints, FusionTiming,
    PlanRecommendation,
};

#[test]
fn default_timing_is_separated() {
    let profile = eligible_profile("pull-in");
    let plan = plan_fusion(&profile, &FusionConstraints::default());
    assert_eq!(plan.timing, FusionTiming::Separated);
    assert!(plan.folded.is_empty());
    assert_eq!(plan.recommendation, PlanRecommendation::UseSeparated);
}

#[test]
fn eligible_in_process_profile_folds_non_critical_seams() {
    let profile = eligible_profile("pull-in");
    let mut c = FusionConstraints::default();
    c.timing = FusionTiming::ExecutionTime;
    let plan = plan_fusion(&profile, &c);
    assert!(plan.timing.is_fused());
    assert!(plan.is_seam_folded(FusionSeamId::MappingClientEncoding));
    assert!(!plan.is_seam_folded(FusionSeamId::MappingDomainApply));
    assert!(
        plan.separated
            .iter()
            .any(|s| s.seam == FusionSeamId::MappingDomainApply
                && s.reason == BlockReason::ReliabilityCritical)
    );
}

#[test]
fn not_in_process_blocks_all_folds() {
    let mut profile = eligible_profile("remote");
    profile.in_process = false;
    let mut c = FusionConstraints::default();
    c.timing = FusionTiming::ExecutionTime;
    c.in_process = false;
    let plan = plan_fusion(&profile, &c);
    assert!(plan.folded.is_empty());
    assert!(
        plan.separated
            .iter()
            .any(|s| s.reason == BlockReason::NotInProcess)
    );
}

#[test]
fn impure_mapping_blocks_encoding_seam() {
    let mut profile = eligible_profile("impure");
    profile.mapping_pure = false;
    let mut c = FusionConstraints::default();
    c.timing = FusionTiming::ExecutionTime;
    let plan = plan_fusion(&profile, &c);
    assert!(!plan.is_seam_folded(FusionSeamId::MappingClientEncoding));
    assert!(
        plan.separated.iter().any(|s| {
            s.seam == FusionSeamId::MappingClientEncoding
                && s.reason == BlockReason::MappingNotPure
        })
    );
    assert!(!plan.suggestions.is_empty());
}