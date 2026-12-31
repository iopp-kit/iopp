//! Fusion plan, block reasons, and suggestions.

use core::fmt;

use super::catalog::{FusionSeamId, RELIABILITY_BARRIERS};
use super::profile::FusionTiming;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockReason {
    NotInProcess,
    MappingNotPure,
    DomainNotIsolated,
    ReliabilityCritical,
    HierarchySkip,
    NoMeasuredGain,
    OverrideWithoutTradeoff,
    CannotUnlock,
    AmbiguousTiming,
    TimingSeparated,
}

impl BlockReason {
    pub fn label(self) -> &'static str {
        match self {
            BlockReason::NotInProcess => "not_in_process",
            BlockReason::MappingNotPure => "mapping_not_pure",
            BlockReason::DomainNotIsolated => "domain_not_isolated",
            BlockReason::ReliabilityCritical => "reliability_critical",
            BlockReason::HierarchySkip => "hierarchy_skip",
            BlockReason::NoMeasuredGain => "no_measured_gain",
            BlockReason::OverrideWithoutTradeoff => "override_without_tradeoff",
            BlockReason::CannotUnlock => "cannot_unlock",
            BlockReason::AmbiguousTiming => "ambiguous_timing",
            BlockReason::TimingSeparated => "timing_separated",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SuggestionKind {
    RequiredToUnlock,
    OptionalGain,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StabilityImpact {
    None,
    EquivalenceOnly,
    TradeoffRequired,
}

#[derive(Debug, Clone)]
pub struct FoldSuggestion {
    pub seam: FusionSeamId,
    pub blocking_condition: Option<BlockReason>,
    pub change: String,
    pub kind: SuggestionKind,
    pub stability_impact: StabilityImpact,
    pub rank: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanRecommendation {
    UseFused,
    UseSeparated,
    SeparatedUntilSuggestionsApplied,
}

#[derive(Debug, Clone)]
pub struct SeparatedSeam {
    pub seam: FusionSeamId,
    pub reason: BlockReason,
}

#[derive(Debug, Clone)]
pub struct FusionPlan {
    pub timing: FusionTiming,
    pub folded: Vec<FusionSeamId>,
    pub separated: Vec<SeparatedSeam>,
    pub barriers: Vec<&'static str>,
    pub suggestions: Vec<FoldSuggestion>,
    pub recommendation: PlanRecommendation,
    pub config_error: Option<BlockReason>,
}

impl FusionPlan {
    pub fn is_seam_folded(&self, seam: FusionSeamId) -> bool {
        self.folded.iter().any(|s| *s == seam)
    }

    pub fn fusion_requested(&self) -> bool {
        self.timing.is_fused()
    }
}

impl fmt::Display for FusionPlan {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "fusion timing: {}", self.timing)?;
        if let Some(err) = self.config_error {
            writeln!(f, "configuration error: {}", err.label())?;
        }
        writeln!(
            f,
            "recommendation: {:?}",
            self.recommendation
        )?;
        writeln!(f, "folded seams:")?;
        for seam in &self.folded {
            writeln!(f, "  - {seam}")?;
        }
        writeln!(f, "separated seams:")?;
        for entry in &self.separated {
            writeln!(f, "  - {} ({})", entry.seam, entry.reason.label())?;
        }
        writeln!(f, "reliability barriers (always explicit):")?;
        for b in RELIABILITY_BARRIERS {
            writeln!(f, "  - {b}")?;
        }
        if !self.suggestions.is_empty() {
            writeln!(f, "suggestions:")?;
            for s in &self.suggestions {
                writeln!(
                    f,
                    "  - [{}] {:?} rank={} {}",
                    s.seam, s.kind, s.rank, s.change
                )?;
            }
        }
        Ok(())
    }
}