from __future__ import annotations

import pytest

from iopp.migration import (
    MigrationBridgeBoundary,
    MigrationConfigurationError,
    StagingSourceDescriptor,
    StagingTargetSurface,
    plan_legacy_staging_helper,
)


@pytest.mark.parametrize("mode", ["dlt", "plain_sql"], ids=["dlt", "plain_sql"])
def test_legacy_staging_helper_with_approved_mode_returns_temporary_helper(
    mode: str,
) -> None:
    helper = plan_legacy_staging_helper(
        provider="acme_legacy",
        lifecycle="migrating",
        source=StagingSourceDescriptor(
            source_name="Acme Legacy",
            source_kind="database",
            mode=mode,
            read_only=True,
            connection_ref="legacy-db",
        ),
        target=StagingTargetSurface(
            schema_name="legacy_staging",
            table_group="customers",
            table_names=("customers_snapshot",),
            refresh_key="nightly",
        ),
        bridge=MigrationBridgeBoundary(
            staging_input_name="customers_snapshot",
            mapping_owner="providers.acme.mapping",
            apply_owner="providers.acme.apply",
        ),
    )

    assert helper.mode == mode
    assert helper.source.mode == mode
    assert helper.removable_after_cutover is True


def test_legacy_staging_helper_without_read_only_source_raises_configuration_error() -> None:
    with pytest.raises(MigrationConfigurationError, match="read-only staging source"):
        plan_legacy_staging_helper(
            provider="acme_legacy",
            lifecycle="migrating",
            source=StagingSourceDescriptor(
                source_name="Acme Legacy",
                source_kind="database",
                mode="dlt",
                read_only=False,
            ),
            target=StagingTargetSurface(
                schema_name="legacy_staging",
                table_group="customers",
                table_names=("customers_snapshot",),
            ),
            bridge=MigrationBridgeBoundary(
                staging_input_name="customers_snapshot",
                mapping_owner="providers.acme.mapping",
            ),
        )


def test_legacy_staging_helper_with_non_staging_schema_raises_configuration_error() -> None:
    with pytest.raises(MigrationConfigurationError, match="schema_name='legacy_staging'"):
        plan_legacy_staging_helper(
            provider="acme_legacy",
            lifecycle="migrating",
            source=StagingSourceDescriptor(
                source_name="Acme Legacy",
                source_kind="database",
                mode="plain_sql",
                read_only=True,
            ),
            target=StagingTargetSurface(
                schema_name="analytics",
                table_group="customers",
                table_names=("customers_snapshot",),
            ),
            bridge=MigrationBridgeBoundary(
                staging_input_name="customers_snapshot",
                mapping_owner="providers.acme.mapping",
            ),
        )
