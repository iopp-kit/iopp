from __future__ import annotations

import pytest

from iopp.migration import (
    MigrationBridgeBoundary,
    MigrationConfigurationError,
    StagingSourceDescriptor,
    StagingTargetSurface,
    plan_legacy_staging_helper,
    validate_migration_bridge_boundary,
)


def test_legacy_staging_bridge_boundary_with_embedded_logic_returns_rejection_outcome() -> None:
    outcome = validate_migration_bridge_boundary(
        MigrationBridgeBoundary(
            staging_input_name="customers_snapshot",
            mapping_owner="providers.acme.mapping",
            ownership_policy_owner="providers.acme.ownership",
            parity_owner="providers.acme.parity",
            helper_embeds_business_logic=True,
        )
    )

    assert outcome.allowed is False
    assert outcome.refresh_record_required is True
    assert "legacy_staging_helper_must_not_embed_provider_mapping" in outcome.reasons
    assert "legacy_staging_helper_must_not_embed_ownership_policy" in outcome.reasons
    assert "legacy_staging_helper_must_not_embed_parity_thresholds" in outcome.reasons


def test_legacy_staging_bridge_boundary_with_embedded_logic_raises_planning_error() -> None:
    with pytest.raises(MigrationConfigurationError, match="must_not_embed_provider_mapping"):
        plan_legacy_staging_helper(
            provider="acme_legacy",
            lifecycle="migrating",
            source=StagingSourceDescriptor(
                source_name="Acme Legacy",
                source_kind="database",
                mode="dlt",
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
                helper_embeds_business_logic=True,
            ),
        )
