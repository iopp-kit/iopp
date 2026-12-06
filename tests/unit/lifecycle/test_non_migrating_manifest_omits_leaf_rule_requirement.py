from __future__ import annotations

import pytest

from iopp.lifecycle import ProviderManifest, lifecycle_contract_input


@pytest.mark.parametrize(
    ("lifecycle", "provider_name"),
    [
        ("parallel", "parallel_example"),
        ("permanent", "permanent_example"),
    ],
    ids=["parallel", "permanent"],
)
def test_non_migrating_manifest_with_contract_derivation_returns_leaf_rule_omitted(
    lifecycle: str,
    provider_name: str,
) -> None:
    manifest = ProviderManifest(
        provider_name=provider_name,
        lifecycle=lifecycle,
        directions=["pull"],
    )

    derived = lifecycle_contract_input(manifest)

    assert derived.requires_leaf_rule is False
