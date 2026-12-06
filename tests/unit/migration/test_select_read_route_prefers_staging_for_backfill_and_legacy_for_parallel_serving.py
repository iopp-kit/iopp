from __future__ import annotations

from iopp.migration import MigrationPhase, ReadPurpose, SourceKind, select_read_route


def test_select_read_route_with_backfill_and_parallel_serving_returns_expected_sources() -> None:
    backfill = select_read_route(
        lifecycle="migrating",
        phase=MigrationPhase.INITIAL_BACKFILL,
        purpose=ReadPurpose.MIGRATION,
        read_source="legacy",
    )
    parallel_serve = select_read_route(
        lifecycle="migrating",
        phase=MigrationPhase.PARALLEL_RUN,
        purpose=ReadPurpose.SERVE,
        read_source="legacy",
    )

    assert backfill.source_kind is SourceKind.LEGACY_STAGING
    assert parallel_serve.source_kind is SourceKind.LEGACY_SOURCE
