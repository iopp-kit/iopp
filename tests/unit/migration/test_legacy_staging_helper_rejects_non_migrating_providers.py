from __future__ import annotations

import pytest

from iopp.migration import (
    MigrationBridgeBoundary,
    MigrationConfigurationError,
    StagingSourceDescriptor,
    StagingTargetSurface,
    plan_legacy_staging_helper,
)


@pytest.mark.parametrize("lifecycle", ["parallel", "permanent"], ids=["parallel", "permanent"])
def test_legacy_staging_helper_with_non_migrating_lifecycle_raises_configuration_error(
    lifecycle: str,
) -> None:
    with pytest.raises(MigrationConfigurationError, match="supports migrating providers only"):
        plan_legacy_staging_helper(
            provider="acme_legacy",
            lifecycle=lifecycle,
            source=StagingSourceDescriptor(
                source_name="Acme Legacy",
                source_kind="view",
                mode="plain_sql",
                read_only=True,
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
