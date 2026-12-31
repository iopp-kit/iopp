//! Fold-enabling suggestion rule table.

use super::catalog::FusionSeamId;
use super::plan::{BlockReason, FoldSuggestion, StabilityImpact, SuggestionKind};
use super::profile::InteractionProfile;

pub fn suggestions_for_seam(
    seam: FusionSeamId,
    reason: BlockReason,
    profile: &InteractionProfile,
) -> Vec<FoldSuggestion> {
    let mut out = Vec::new();
    let rank_base = match reason {
        BlockReason::MappingNotPure | BlockReason::DomainNotIsolated | BlockReason::NotInProcess
        | BlockReason::HierarchySkip => 10,
        BlockReason::ReliabilityCritical | BlockReason::CannotUnlock => 20,
        _ => 30,
    };

    match reason {
        BlockReason::NotInProcess => {
            out.push(FoldSuggestion {
                seam,
                blocking_condition: Some(reason),
                change: "Run the interaction in-process or keep fusion timing separated; do not fold across process boundaries.".into(),
                kind: SuggestionKind::RequiredToUnlock,
                stability_impact: StabilityImpact::None,
                rank: rank_base,
            });
        }
        BlockReason::MappingNotPure => {
            out.push(FoldSuggestion {
                seam,
                blocking_condition: Some(reason),
                change: "Move persistence or I/O out of integration mapping into domain apply or a service step.".into(),
                kind: SuggestionKind::RequiredToUnlock,
                stability_impact: StabilityImpact::EquivalenceOnly,
                rank: rank_base,
            });
        }
        BlockReason::DomainNotIsolated => {
            out.push(FoldSuggestion {
                seam,
                blocking_condition: Some(reason),
                change: "Remove integration client or transport calls from domain code.".into(),
                kind: SuggestionKind::RequiredToUnlock,
                stability_impact: StabilityImpact::EquivalenceOnly,
                rank: rank_base,
            });
        }
        BlockReason::ReliabilityCritical => {
            out.push(FoldSuggestion {
                seam,
                blocking_condition: Some(reason),
                change: "Keep the durability barrier; fold only eligible prefix/suffix work adjacent to this seam.".into(),
                kind: SuggestionKind::RequiredToUnlock,
                stability_impact: StabilityImpact::TradeoffRequired,
                rank: rank_base,
            });
        }
        BlockReason::HierarchySkip => {
            out.push(FoldSuggestion {
                seam,
                blocking_condition: Some(reason),
                change: "Preserve the service interaction hierarchy; do not skip orchestration.".into(),
                kind: SuggestionKind::RequiredToUnlock,
                stability_impact: StabilityImpact::TradeoffRequired,
                rank: rank_base,
            });
        }
        BlockReason::CannotUnlock => {
            out.push(FoldSuggestion {
                seam,
                blocking_condition: Some(reason),
                change: "Folding is not available without violating stability rules (constitution I / IV).".into(),
                kind: SuggestionKind::RequiredToUnlock,
                stability_impact: StabilityImpact::TradeoffRequired,
                rank: rank_base,
            });
        }
        BlockReason::OverrideWithoutTradeoff => {
            out.push(FoldSuggestion {
                seam,
                blocking_condition: Some(reason),
                change: "Attach a documented stability tradeoff record before enabling reliability_override.".into(),
                kind: SuggestionKind::RequiredToUnlock,
                stability_impact: StabilityImpact::TradeoffRequired,
                rank: rank_base,
            });
        }
        BlockReason::NoMeasuredGain => {
            out.push(FoldSuggestion {
                seam,
                blocking_condition: Some(reason),
                change: "Keep separated timing for this workload; fusion offers no measured gain.".into(),
                kind: SuggestionKind::OptionalGain,
                stability_impact: StabilityImpact::None,
                rank: rank_base,
            });
        }
        BlockReason::AmbiguousTiming | BlockReason::TimingSeparated => {}
    }

    if profile.copy_elision
        && reason == BlockReason::TimingSeparated
        && seam == FusionSeamId::MappingClientEncoding
    {
        out.push(FoldSuggestion {
            seam,
            blocking_condition: None,
            change: "Enable copy elision / pass-through mapping to reduce extra owned buffers on the hot path.".into(),
            kind: SuggestionKind::OptionalGain,
            stability_impact: StabilityImpact::EquivalenceOnly,
            rank: 50,
        });
    }

    out.sort_by_key(|s| s.rank);
    out
}

pub fn optional_gain_suggestions(
    seam: FusionSeamId,
    profile: &InteractionProfile,
) -> Vec<FoldSuggestion> {
    let mut out = Vec::new();
    if profile.copy_elision {
        out.push(FoldSuggestion {
            seam,
            blocking_condition: None,
            change: "Batch inbox/outbox claim sizes or reduce intermediate copies on an already foldable seam.".into(),
            kind: SuggestionKind::OptionalGain,
            stability_impact: StabilityImpact::EquivalenceOnly,
            rank: 100,
        });
    }
    out
}