from __future__ import annotations

from collections.abc import Iterable

from pydantic import BaseModel, ConfigDict

from iopp.integration.governance.runtime.lifecycle.manifest import (
    Direction,
    Lifecycle,
    ProviderManifest,
)


class LifecycleContractInput(BaseModel):
    model_config = ConfigDict(frozen=True)

    provider_name: str
    lifecycle: Lifecycle
    requires_leaf_rule: bool
    allowed_directions: frozenset[Direction]


def lifecycle_contract_input(manifest: ProviderManifest) -> LifecycleContractInput:
    return LifecycleContractInput(
        provider_name=manifest.provider_name,
        lifecycle=manifest.lifecycle,
        requires_leaf_rule=manifest.lifecycle is Lifecycle.MIGRATING,
        allowed_directions=manifest.directions,
    )


def lifecycle_contract_inputs(
    manifests: Iterable[ProviderManifest],
) -> tuple[LifecycleContractInput, ...]:
    return tuple(lifecycle_contract_input(manifest) for manifest in manifests)
