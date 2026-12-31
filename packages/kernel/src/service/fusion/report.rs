//! Equivalence snapshots and fusion performance reports.

use core::fmt;

use super::plan::FusionPlan;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EquivalenceSnapshot {
    pub applied_count: usize,
    pub bookmark: Option<u64>,
    pub failure_sublayer: Option<String>,
    pub failure_kind: Option<String>,
    pub inbox_quarantine: usize,
    pub outbox_pending: usize,
}

impl EquivalenceSnapshot {
    pub fn outcomes_match(&self, other: &EquivalenceSnapshot) -> bool {
        self.applied_count == other.applied_count
            && self.bookmark == other.bookmark
            && self.failure_sublayer == other.failure_sublayer
            && self.failure_kind == other.failure_kind
            && self.inbox_quarantine == other.inbox_quarantine
            && self.outbox_pending == other.outbox_pending
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReferenceWorkloadId {
    PushOutSmall,
    PullInBatch,
    PushInMapped,
    CopyHeavyMap,
}

impl ReferenceWorkloadId {
    pub fn id_str(self) -> &'static str {
        match self {
            ReferenceWorkloadId::PushOutSmall => "push_out_small",
            ReferenceWorkloadId::PullInBatch => "pull_in_batch",
            ReferenceWorkloadId::PushInMapped => "push_in_mapped",
            ReferenceWorkloadId::CopyHeavyMap => "copy_heavy_map",
        }
    }
}

#[derive(Debug, Clone)]
pub struct WorkloadMetrics {
    pub workload: ReferenceWorkloadId,
    pub separated_median_ns: u64,
    pub separated_p95_ns: u64,
    pub compile_fused_p95_ns: Option<u64>,
    pub execution_fused_p95_ns: Option<u64>,
    pub separated_throughput_per_min: f64,
}

impl WorkloadMetrics {
    pub fn gain_ratio_execution(&self) -> Option<f64> {
        let fused = self.execution_fused_p95_ns?;
        if self.separated_p95_ns == 0 {
            return None;
        }
        Some(fused as f64 / self.separated_p95_ns as f64)
    }
}

#[derive(Debug, Clone)]
pub struct FusionReport {
    pub plan: FusionPlan,
    pub equivalence_passed: bool,
    pub metrics: Vec<WorkloadMetrics>,
    pub recommend_separated: bool,
}

impl FusionReport {
    pub fn meets_sc001_on_copy_heavy(&self) -> bool {
        if !self.equivalence_passed {
            return false;
        }
        let Some(m) = self
            .metrics
            .iter()
            .find(|w| w.workload == ReferenceWorkloadId::CopyHeavyMap)
        else {
            return false;
        };
        let threshold = (m.separated_p95_ns as f64 * 0.85) as u64;
        m.compile_fused_p95_ns
            .is_some_and(|p| p <= threshold)
            || m.execution_fused_p95_ns
                .is_some_and(|p| p <= threshold)
    }
}

impl fmt::Display for FusionReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "{}", self.plan)?;
        writeln!(
            f,
            "equivalence_passed: {}",
            self.equivalence_passed
        )?;
        for m in &self.metrics {
            writeln!(f, "workload {}:", m.workload.id_str())?;
            let _ = writeln!(
                f,
                "  separated median_ns={} p95_ns={} throughput/min={}",
                m.separated_median_ns, m.separated_p95_ns, m.separated_throughput_per_min
            );
            if let Some(p) = m.compile_fused_p95_ns {
                writeln!(f, "  compile_time fused p95_ns={p}")?;
            }
            if let Some(p) = m.execution_fused_p95_ns {
                writeln!(f, "  execution_time fused p95_ns={p}")?;
            }
        }
        if self.recommend_separated {
            writeln!(f, "recommendation: use separated for this profile")?;
        }
        Ok(())
    }
}