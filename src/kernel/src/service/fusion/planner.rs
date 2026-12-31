//! Pure fusion planner.

use super::catalog::{self, FusionSeamId};
use super::plan::{
    BlockReason, FoldSuggestion, FusionPlan, PlanRecommendation, SeparatedSeam,
};
use super::profile::{ConstraintError, FusionConstraints, FusionTiming, InteractionProfile};
use super::suggest::{optional_gain_suggestions, suggestions_for_seam};

fn deployment_in_process(profile: &InteractionProfile, constraints: &FusionConstraints) -> bool {
    profile.in_process && constraints.in_process
}

fn block_reason_for_seam(
    seam: FusionSeamId,
    profile: &InteractionProfile,
    constraints: &FusionConstraints,
    timing: FusionTiming,
) -> Option<BlockReason> {
    if !timing.is_fused() {
        return Some(BlockReason::TimingSeparated);
    }
    if !deployment_in_process(profile, constraints) {
        return Some(BlockReason::NotInProcess);
    }
    if seam.reliability_critical() {
        if constraints.reliability_override && constraints.tradeoff_documented {
            return None;
        }
        return Some(BlockReason::ReliabilityCritical);
    }
    match seam {
        FusionSeamId::MappingClientEncoding => {
            if !profile.mapping_pure {
                return Some(BlockReason::MappingNotPure);
            }
            if !profile.encoding_in_process {
                return Some(BlockReason::NotInProcess);
            }
            if !profile.domain_isolated {
                return Some(BlockReason::DomainNotIsolated);
            }
        }
        FusionSeamId::ServiceClient => {
            if !profile.preserves_service_hierarchy {
                return Some(BlockReason::HierarchySkip);
            }
        }
        FusionSeamId::ClientTransport => {}
        FusionSeamId::MappingDomainApply => return Some(BlockReason::ReliabilityCritical),
    }
    None
}

/// Plan which seams fold for the given profile and constraints.
pub fn plan_fusion(
    profile: &InteractionProfile,
    constraints: &FusionConstraints,
) -> FusionPlan {
    let mut config_error = None;
    let timing = if let Err(err) = constraints.validate() {
        config_error = Some(match err {
            ConstraintError::AmbiguousTiming => BlockReason::AmbiguousTiming,
            ConstraintError::OverrideWithoutTradeoff => BlockReason::OverrideWithoutTradeoff,
        });
        FusionTiming::Separated
    } else {
        constraints.timing
    };

    let mut folded = Vec::new();
    let mut separated = Vec::new();
    let mut suggestions: Vec<FoldSuggestion> = Vec::new();

    for seam in FusionSeamId::ALL {
        if let Some(reason) = block_reason_for_seam(seam, profile, constraints, timing) {
            if timing.is_fused() || reason != BlockReason::TimingSeparated {
                separated.push(SeparatedSeam { seam, reason });
                if timing.is_fused() {
                    suggestions.extend(suggestions_for_seam(seam, reason, profile));
                }
            }
        } else {
            folded.push(seam);
            suggestions.extend(optional_gain_suggestions(seam, profile));
        }
    }

  // mapping_domain_apply is never auto-folded in v1
    folded.retain(|s| !s.reliability_critical());
    if !folded.iter().any(|s| *s == FusionSeamId::MappingDomainApply) {
        if !separated
            .iter()
            .any(|e| e.seam == FusionSeamId::MappingDomainApply)
        {
            separated.push(SeparatedSeam {
                seam: FusionSeamId::MappingDomainApply,
                reason: BlockReason::ReliabilityCritical,
            });
        }
    }

    let recommendation = if config_error.is_some() {
        PlanRecommendation::UseSeparated
    } else if !timing.is_fused() {
        PlanRecommendation::UseSeparated
    } else if folded.is_empty() {
        PlanRecommendation::SeparatedUntilSuggestionsApplied
    } else {
        PlanRecommendation::UseFused
    };

    suggestions.sort_by_key(|s| s.rank);

    FusionPlan {
        timing,
        folded,
        separated,
        barriers: catalog::RELIABILITY_BARRIERS.to_vec(),
        suggestions,
        recommendation,
        config_error,
    }
}