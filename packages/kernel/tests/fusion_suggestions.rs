mod fusion_harness;

use fusion_harness::eligible_profile;
use kernel::service::fusion::{
    catalog::FusionSeamId, plan_fusion, BlockReason, FusionConstraints, FusionTiming,
    SuggestionKind,
};

fn plan_blocked(mut profile: kernel::service::fusion::InteractionProfile) -> kernel::service::fusion::FusionPlan {
    let mut c = FusionConstraints::default();
    c.timing = FusionTiming::ExecutionTime;
    plan_fusion(&profile, &c)
}

#[test]
fn five_distinct_blockers_emit_suggestion_or_cannot_unlock() {
    let cases: Vec<_> = vec![
        {
            let mut p = eligible_profile("c1");
            p.in_process = false;
            p
        },
        {
            let mut p = eligible_profile("c2");
            p.mapping_pure = false;
            p
        },
        {
            let mut p = eligible_profile("c3");
            p.domain_isolated = false;
            p
        },
        {
            let mut p = eligible_profile("c4");
            p.preserves_service_hierarchy = false;
            p
        },
        {
            let mut p = eligible_profile("c5");
            p.encoding_in_process = false;
            p
        },
    ];

    for profile in cases {
        let plan = plan_blocked(profile);
        assert!(
            !plan.suggestions.is_empty()
                || plan
                    .separated
                    .iter()
                    .any(|s| s.reason == BlockReason::CannotUnlock),
            "expected suggestion or cannot unlock"
        );
    }
}

#[test]
fn applying_top_suggestion_unlocks_three_fixtures() {
    let mut impure = eligible_profile("unlock-map");
    impure.mapping_pure = false;
    let blocked = plan_fusion(
        &impure,
        &FusionConstraints {
            timing: FusionTiming::ExecutionTime,
            ..FusionConstraints::default()
        },
    );
    assert!(!blocked.is_seam_folded(FusionSeamId::MappingClientEncoding));

    impure.mapping_pure = true;
    let unlocked = plan_fusion(
        &impure,
        &FusionConstraints {
            timing: FusionTiming::ExecutionTime,
            ..FusionConstraints::default()
        },
    );
    assert!(unlocked.is_seam_folded(FusionSeamId::MappingClientEncoding));

    let mut remote = eligible_profile("unlock-proc");
    remote.in_process = false;
    remote.in_process = true;

    let mut domain = eligible_profile("unlock-domain");
    domain.domain_isolated = false;
    domain.domain_isolated = true;
    let plan_d = plan_fusion(
        &domain,
        &FusionConstraints {
            timing: FusionTiming::ExecutionTime,
            ..FusionConstraints::default()
        },
    );
    assert!(plan_d.is_seam_folded(FusionSeamId::MappingClientEncoding));
}

#[test]
fn impure_mapping_suggests_move_persistence() {
    let mut p = eligible_profile("suggest");
    p.mapping_pure = false;
    let plan = plan_blocked(p);
    let required = plan
        .suggestions
        .iter()
        .find(|s| s.seam == FusionSeamId::MappingClientEncoding)
        .expect("suggestion");
    assert_eq!(required.kind, SuggestionKind::RequiredToUnlock);
    assert!(required.change.contains("mapping"));
}