from __future__ import annotations

from datetime import UTC, datetime, timedelta

from iopp.migration import (
    MigrationBridgeBoundary,
    StagingSourceDescriptor,
    StagingTargetSurface,
    plan_legacy_staging_helper,
    record_staging_refresh,
)


def test_legacy_staging_refresh_record_with_completed_run_returns_last_complete_timestamp() -> None:
    helper = _build_helper(mode="dlt")
    started_at = datetime(2026, 12, 6, 10, 0, tzinfo=UTC)
    completed_at = started_at + timedelta(minutes=12)

    record = record_staging_refresh(
        helper=helper,
        started_at=started_at,
        completed_at=completed_at,
        status="completed",
        row_count=250,
    )

    assert record.status == "completed"
    assert record.completed_at == completed_at
    assert record.last_complete_at == completed_at
    assert record.row_count == 250


def test_legacy_staging_refresh_record_with_partial_after_complete_reports_provenance() -> None:
    helper = _build_helper(mode="plain_sql")
    last_complete_at = datetime(2026, 12, 5, 23, 45, tzinfo=UTC)
    started_at = datetime(2026, 12, 6, 11, 0, tzinfo=UTC)

    record = record_staging_refresh(
        helper=helper,
        started_at=started_at,
        status="partial",
        last_complete_at=last_complete_at,
        failure_reason="timeout while copying invoices",
    )

    assert record.source_name == "Acme Legacy"
    assert record.target_schema == "legacy_staging"
    assert record.target_tables == ("customers_snapshot", "invoices_snapshot")
    assert record.status == "partial"
    assert record.last_complete_at == last_complete_at
    assert record.failure_reason == "timeout while copying invoices"


def _build_helper(*, mode: str):
    return plan_legacy_staging_helper(
        provider="acme_legacy",
        lifecycle="migrating",
        source=StagingSourceDescriptor(
            source_name="Acme Legacy",
            source_kind="export",
            mode=mode,
            read_only=True,
            extraction_notes="nightly export into app-owned staging storage",
        ),
        target=StagingTargetSurface(
            schema_name="legacy_staging",
            table_group="customers_and_invoices",
            table_names=("customers_snapshot", "invoices_snapshot"),
        ),
        bridge=MigrationBridgeBoundary(
            staging_input_name="customers_and_invoices",
            mapping_owner="providers.acme.mapping",
            apply_owner="providers.acme.apply",
            parity_owner="providers.acme.parity",
        ),
    )
