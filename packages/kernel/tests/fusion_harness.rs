//! Shared fixtures for fusion integration tests.

use kernel::integration::client::operation::Read;
use kernel::integration::client::ClientError;
use kernel::integration::domain::{Content, ContentError};
use kernel::integration::mapping::{Map, MappingError};
use kernel::service::fusion::{
    plan_fusion, EquivalenceSnapshot, FusionConstraints, FusionPlan, FusionTiming,
    InteractionProfile,
};
use kernel::service::gating::Direction;
use kernel::service::interaction::directions::PullIn;
use kernel::service::store::InMemoryStore;
use kernel::{IntegrationError, Store};

pub struct FixedRead {
    pub rows: Vec<Vec<u8>>,
}

impl Read for FixedRead {
    fn overlap(&self) -> u64 {
        0
    }

    fn call(&self, _since: Option<u64>) -> Result<Vec<Vec<u8>>, ClientError> {
        Ok(self.rows.clone())
    }

    fn position(&self, dto: &[u8]) -> u64 {
        dto.first().copied().unwrap_or(0) as u64
    }
}

pub struct CountingContent {
    pub applied: std::sync::Arc<std::sync::atomic::AtomicUsize>,
}

impl Content for CountingContent {
    fn apply(&self, _payload: &[u8]) -> Result<(), ContentError> {
        self.applied
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(())
    }

    fn outbound_key(&self, payload: &[u8]) -> String {
        format!("k:{:?}", payload)
    }
}

/// Extra mapping passes to simulate separated encoding hops (harness only).
pub struct HopMap<M> {
    pub inner: M,
    pub hops: u32,
}

impl<M: Map> Map for HopMap<M> {
    fn map_in(&self, wire: &[u8]) -> Result<Vec<u8>, MappingError> {
        let mut buf = wire.to_vec();
        for _ in 0..self.hops {
            buf = self.inner.map_in(&buf)?;
        }
        Ok(buf)
    }

    fn map_out(&self, domain: &[u8]) -> Result<Vec<u8>, MappingError> {
        self.inner.map_out(domain)
    }
}

pub fn eligible_profile(id: &str) -> InteractionProfile {
    InteractionProfile {
        interaction_id: id.into(),
        direction: Direction::Pull,
        in_process: true,
        mapping_pure: true,
        domain_isolated: true,
        encoding_in_process: true,
        copy_elision: true,
        content_type: None,
        preserves_service_hierarchy: true,
    }
}

pub fn constraints_execution_fused() -> FusionConstraints {
    FusionConstraints {
        timing: FusionTiming::ExecutionTime,
        ..FusionConstraints::default()
    }
}

pub fn constraints_separated() -> FusionConstraints {
    FusionConstraints::default()
}

pub fn execution_fused_plan(profile: &InteractionProfile) -> FusionPlan {
    plan_fusion(profile, &constraints_execution_fused())
}

pub fn snapshot_pull_in(
    store: &InMemoryStore,
    interaction_id: &str,
    applied: usize,
    err: Option<&IntegrationError>,
) -> EquivalenceSnapshot {
    EquivalenceSnapshot {
        applied_count: applied,
        bookmark: store.bookmark(interaction_id),
        failure_sublayer: err.map(|e| format!("{:?}", e.failure.sublayer)),
        failure_kind: err.map(|e| format!("{:?}", e.failure.kind)),
        inbox_quarantine: 0,
        outbox_pending: 0,
    }
}

pub fn run_pull_in_modes(
    interaction_id: &str,
    rows: Vec<Vec<u8>>,
) -> (
    EquivalenceSnapshot,
    EquivalenceSnapshot,
    EquivalenceSnapshot,
) {
    let profile = eligible_profile(interaction_id);
    let plan = execution_fused_plan(&profile);

    let applied_flag = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let content = CountingContent {
        applied: std::sync::Arc::clone(&applied_flag),
    };

    let separated = PullIn {
        id: interaction_id.into(),
        operation: FixedRead {
            rows: rows.clone(),
        },
        mapping: HopMap {
            inner: kernel::integration::mapping::IdentityMap,
            hops: 3,
        },
        content: CountingContent {
            applied: std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        },
        within: None,
    };

    let mut store_sep = InMemoryStore::new();
    let sep_applied = separated.run(&mut store_sep).expect("separated run");
    let snap_sep = snapshot_pull_in(&store_sep, interaction_id, sep_applied, None);

    let fused = PullIn {
        id: interaction_id.into(),
        operation: FixedRead { rows: rows.clone() },
        mapping: HopMap {
            inner: kernel::integration::mapping::IdentityMap,
            hops: 1,
        },
        content,
        within: None,
    };

    let mut store_fused = InMemoryStore::new();
    let fused_applied = fused
        .run_with_plan(&mut store_fused, &plan)
        .expect("fused run");
    let snap_fused = snapshot_pull_in(&store_fused, interaction_id, fused_applied, None);

    let compile_plan = {
        let mut c = FusionConstraints::default();
        c.timing = FusionTiming::CompileTime;
        plan_fusion(&profile, &c)
    };
    let mut store_compile = InMemoryStore::new();
    let compile_applied = fused
        .run_with_plan(&mut store_compile, &compile_plan)
        .expect("compile-time plan run");
    let snap_compile = snapshot_pull_in(&store_compile, interaction_id, compile_applied, None);

    (snap_sep, snap_fused, snap_compile)
}