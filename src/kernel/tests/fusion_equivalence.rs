mod fusion_harness;

use fusion_harness::run_pull_in_modes;
use kernel::integration::mapping::{Map, MappingError};

struct BadInMap;

impl Map for BadInMap {
    fn map_in(&self, _: &[u8]) -> Result<Vec<u8>, MappingError> {
        Err(MappingError::new("bad wire"))
    }

    fn map_out(&self, domain: &[u8]) -> Result<Vec<u8>, MappingError> {
        Ok(domain.to_vec())
    }
}

#[test]
fn separated_compile_and_execution_fused_match_on_pull_in_fixtures() {
    let (sep, fused, compile) = run_pull_in_modes("equiv-pull", vec![vec![1, 2, 3]]);
    assert!(sep.outcomes_match(&fused));
    assert!(sep.outcomes_match(&compile));
    assert_eq!(sep.applied_count, 1);
}

#[test]
fn mapping_failure_keeps_classification_across_timings() {
    use kernel::service::fusion::{plan_fusion, FusionConstraints, FusionTiming};
    use kernel::service::interaction::directions::PullIn;
    use kernel::service::store::InMemoryStore;

    let profile = fusion_harness::eligible_profile("map-fail");
    let mut c = FusionConstraints::default();
    c.timing = FusionTiming::ExecutionTime;
    let plan = plan_fusion(&profile, &c);

    let pull = PullIn {
        id: "map-fail".into(),
        operation: fusion_harness::FixedRead {
            rows: vec![b"x".to_vec()],
        },
        mapping: BadInMap,
        content: fusion_harness::CountingContent {
            applied: std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        },
        within: None,
    };

    let mut store_sep = InMemoryStore::new();
    let sep_err = pull.run(&mut store_sep).unwrap_err();

    let mut store_fused = InMemoryStore::new();
    let fused_err = pull.run_with_plan(&mut store_fused, &plan).unwrap_err();

    assert_eq!(sep_err.failure.sublayer, fused_err.failure.sublayer);
    assert_eq!(sep_err.failure.kind, fused_err.failure.kind);
}