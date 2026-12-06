from __future__ import annotations

from iopp.migration import MigrationPhase, ReadPurpose, SourceKind, select_read_route


def test_select_read_route_with_cutover_complete_returns_new_production() -> None:
    route = select_read_route(
        lifecycle="migrating",
        phase=MigrationPhase.CUTOVER,
        purpose=ReadPurpose.SERVE,
        read_source="new",
    )

    assert route.source_kind is SourceKind.NEW_PRODUCTION
