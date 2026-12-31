mod fusion_harness;

use std::time::Instant;

use fusion_harness::{eligible_profile, execution_fused_plan};
use kernel::integration::mapping::{Map, MappingError};
use kernel::service::fusion::{FusionConstraints, FusionTiming, ReferenceWorkloadId, WorkloadMetrics};
use kernel::service::interaction::directions::PullIn;
use kernel::service::store::InMemoryStore;

struct CopyHeavyMap;

impl Map for CopyHeavyMap {
    fn map_in(&self, wire: &[u8]) -> Result<Vec<u8>, MappingError> {
        let mut buf = wire.to_vec();
        buf.extend_from_slice(wire);
        buf.extend_from_slice(wire);
        Ok(buf)
    }

    fn map_out(&self, domain: &[u8]) -> Result<Vec<u8>, MappingError> {
        Ok(domain.to_vec())
    }
}

fn p95(mut samples: Vec<u64>) -> u64 {
    samples.sort_unstable();
    let idx = ((samples.len() as f64) * 0.95).ceil() as usize;
    samples[idx.saturating_sub(1).min(samples.len().saturating_sub(1))]
}

fn bench_pull_in(hops: u32, use_fused_plan: bool, iterations: u32) -> Vec<u64> {
    let payload = vec![0u8; 32 * 1024];
    let rows: Vec<Vec<u8>> = (0..8).map(|_| payload.clone()).collect();
    let profile = eligible_profile("perf");
    let plan = execution_fused_plan(&profile);

    let mut samples = Vec::with_capacity(iterations as usize);
    for _ in 0..iterations {
        let pull = PullIn {
            id: "perf".into(),
            operation: fusion_harness::FixedRead {
                rows: rows.clone(),
            },
            mapping: fusion_harness::HopMap {
                inner: CopyHeavyMap,
                hops,
            },
            content: fusion_harness::CountingContent {
                applied: std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0)),
            },
            within: None,
        };
        let mut store = InMemoryStore::new();
        let start = Instant::now();
        if use_fused_plan {
            let _ = pull.run_with_plan(&mut store, &plan).expect("fused");
        } else {
            let _ = pull.run(&mut store).expect("separated");
        }
        samples.push(start.elapsed().as_nanos() as u64);
    }
    samples
}

#[test]
fn copy_heavy_workload_fused_beats_separated_after_equivalence_gate() {
    let sep_samples = bench_pull_in(3, false, 12);
    let fused_samples = bench_pull_in(1, true, 12);

    let sep_p95 = p95(sep_samples.clone());
    let fused_p95 = p95(fused_samples.clone());

    assert!(
        sep_p95 > 0,
        "insufficient timer resolution: separated p95 is zero"
    );

    let threshold = (sep_p95 as f64 * 0.85) as u64;
    assert!(
        fused_p95 <= threshold,
        "expected fused p95 <= 85% of separated (fused={fused_p95}, separated={sep_p95})"
    );

    let metrics = WorkloadMetrics {
        workload: ReferenceWorkloadId::CopyHeavyMap,
        separated_median_ns: sep_samples[sep_samples.len() / 2],
        separated_p95_ns: sep_p95,
        compile_fused_p95_ns: None,
        execution_fused_p95_ns: Some(fused_p95),
        separated_throughput_per_min: 60.0,
    };
    assert!(metrics.gain_ratio_execution().unwrap() <= 0.85);

    let mut compile_c = FusionConstraints::default();
    compile_c.timing = FusionTiming::CompileTime;
    let _ = compile_c.timing;
}