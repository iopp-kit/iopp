from __future__ import annotations

from iopp.integration.governance.peers.migration.phases import (
    LifecycleKind,
    LifecycleReadSource,
    MigrationConfigurationError,
    MigrationPhase,
    ReadPurpose,
    ReadRoute,
    SourceKind,
    validate_lifecycle_kind,
    validate_migration_phase,
    validate_read_purpose,
    validate_read_source,
)


def select_read_route(
    *,
    lifecycle: LifecycleKind | str,
    phase: MigrationPhase | str,
    purpose: ReadPurpose | str,
    read_source: LifecycleReadSource | str,
) -> ReadRoute:
    lifecycle_kind = validate_lifecycle_kind(lifecycle)
    if lifecycle_kind != "migrating":
        raise MigrationConfigurationError(
            "select_read_route() supports migrating providers only; pass lifecycle='migrating'"
        )

    resolved_phase = validate_migration_phase(phase)
    resolved_purpose = validate_read_purpose(purpose)
    resolved_read_source = validate_read_source(read_source)

    if resolved_purpose is ReadPurpose.MIGRATION:
        return _migration_route(resolved_phase)
    if resolved_purpose is ReadPurpose.PARITY:
        return _parity_route(resolved_phase)
    if resolved_purpose is ReadPurpose.SERVE:
        return _serve_route(resolved_phase, resolved_read_source)
    if resolved_purpose is ReadPurpose.ROLLBACK:
        return _rollback_route(resolved_phase, resolved_read_source)

    raise MigrationConfigurationError(f"Unsupported read purpose: {resolved_purpose!r}")


def _migration_route(phase: MigrationPhase) -> ReadRoute:
    if phase in {
        MigrationPhase.PREPARE,
        MigrationPhase.INITIAL_BACKFILL,
        MigrationPhase.INCREMENTAL_CATCH_UP,
    }:
        return ReadRoute(
            purpose=ReadPurpose.MIGRATION,
            source_kind=SourceKind.LEGACY_STAGING,
            reason="migration_backfill_prefers_legacy_staging_before_cutover",
        )
    if phase in {MigrationPhase.PARALLEL_RUN, MigrationPhase.PARITY_GATE}:
        return ReadRoute(
            purpose=ReadPurpose.MIGRATION,
            source_kind=SourceKind.LEGACY_SOURCE,
            reason="migration_reconciliation_stays_on_legacy_until_cutover",
        )
    if phase in {MigrationPhase.CUTOVER, MigrationPhase.ROLLBACK_WINDOW}:
        return ReadRoute(
            purpose=ReadPurpose.MIGRATION,
            source_kind=SourceKind.DIAGNOSTIC_ONLY,
            reason="migration_backfill_after_cutover_is_diagnostic_only",
        )
    if phase is MigrationPhase.DECOMMISSION:
        return ReadRoute(
            purpose=ReadPurpose.MIGRATION,
            source_kind=SourceKind.DIAGNOSTIC_ONLY,
            reason="migration_work_is_disabled_after_decommission",
        )
    raise MigrationConfigurationError(f"Unsupported migration phase: {phase!r}")


def _parity_route(phase: MigrationPhase) -> ReadRoute:
    if phase in {MigrationPhase.PARALLEL_RUN, MigrationPhase.PARITY_GATE}:
        return ReadRoute(
            purpose=ReadPurpose.PARITY,
            source_kind=SourceKind.LEGACY_SOURCE,
            reason="parity_reads_legacy_side_while_comparing_against_new_production",
        )
    if phase is MigrationPhase.ROLLBACK_WINDOW:
        return ReadRoute(
            purpose=ReadPurpose.PARITY,
            source_kind=SourceKind.DIAGNOSTIC_ONLY,
            reason="parity_during_rollback_window_is_diagnostic_only",
        )
    message = (
        "Parity reads are only valid in parallel_run, parity_gate, or rollback_window, "
        f"got {phase!r}"
    )
    raise MigrationConfigurationError(
        message
    )


def _serve_route(phase: MigrationPhase, read_source: LifecycleReadSource) -> ReadRoute:
    if phase in {
        MigrationPhase.PREPARE,
        MigrationPhase.INITIAL_BACKFILL,
        MigrationPhase.INCREMENTAL_CATCH_UP,
        MigrationPhase.PARALLEL_RUN,
        MigrationPhase.PARITY_GATE,
    }:
        source_kind = (
            SourceKind.LEGACY_SOURCE if read_source == "legacy" else SourceKind.NEW_PRODUCTION
        )
        return ReadRoute(
            purpose=ReadPurpose.SERVE,
            source_kind=source_kind,
            reason="serving_reads_follow_lifecycle_read_source_before_cutover_is_finalized",
        )
    if phase in {MigrationPhase.CUTOVER, MigrationPhase.DECOMMISSION}:
        return ReadRoute(
            purpose=ReadPurpose.SERVE,
            source_kind=SourceKind.NEW_PRODUCTION,
            reason="cutover_completed_so_serving_reads_use_new_production",
        )
    if phase is MigrationPhase.ROLLBACK_WINDOW:
        source_kind = (
            SourceKind.LEGACY_SOURCE if read_source == "legacy" else SourceKind.NEW_PRODUCTION
        )
        reason = (
            "rollback_selected_so_serving_reads_make_legacy_use_explicit"
            if read_source == "legacy"
            else "rollback_window_keeps_new_production_until_rollback_is_selected"
        )
        return ReadRoute(
            purpose=ReadPurpose.SERVE,
            source_kind=source_kind,
            reason=reason,
        )
    raise MigrationConfigurationError(f"Unsupported serve phase: {phase!r}")


def _rollback_route(phase: MigrationPhase, read_source: LifecycleReadSource) -> ReadRoute:
    if phase is not MigrationPhase.ROLLBACK_WINDOW:
        raise MigrationConfigurationError(
            f"Rollback reads require rollback_window phase, got {phase!r}"
        )
    if read_source == "legacy":
        return ReadRoute(
            purpose=ReadPurpose.ROLLBACK,
            source_kind=SourceKind.LEGACY_SOURCE,
            reason="rollback_window_uses_legacy_source_after_read_source_reversal",
        )
    return ReadRoute(
        purpose=ReadPurpose.ROLLBACK,
        source_kind=SourceKind.DIAGNOSTIC_ONLY,
        reason="rollback_requested_but_read_source_has_not_reversed_to_legacy",
    )
