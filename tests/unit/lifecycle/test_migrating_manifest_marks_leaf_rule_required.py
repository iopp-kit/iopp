from __future__ import annotations

from iopp.lifecycle import Lifecycle, ProviderManifest, lifecycle_contract_input


def test_migrating_manifest_with_contract_derivation_returns_leaf_rule_required() -> None:
    manifest = ProviderManifest(
        provider_name="example",
        lifecycle="migrating",
        directions=["pull", "parity"],
    )

    derived = lifecycle_contract_input(manifest)

    assert derived.provider_name == "example"
    assert derived.lifecycle is Lifecycle.MIGRATING
    assert derived.requires_leaf_rule is True
    assert {direction.value for direction in derived.allowed_directions} == {"pull", "parity"}
