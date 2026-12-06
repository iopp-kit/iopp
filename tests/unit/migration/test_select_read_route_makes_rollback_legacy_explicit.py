from __future__ import annotations

from iopp.migration import MigrationPhase, ReadPurpose, SourceKind, select_read_route


def test_select_read_route_with_rollback_window_and_legacy_source_returns_legacy_route() -> None:
    route = select_read_route(
        lifecycle="migrating",
        phase=MigrationPhase.ROLLBACK_WINDOW,
        purpose=ReadPurpose.ROLLBACK,
        read_source="legacy",
    )

    assert route.source_kind is SourceKind.LEGACY_SOURCE
