from __future__ import annotations

from iopp.integration.governance.runtime.lifecycle.manifest import (
    Direction,
    Lifecycle,
    ProviderManifest,
)
from iopp.integration.governance.runtime.lifecycle.switches import (
    DirectionState,
    LifecycleSwitchSnapshot,
    ParityMode,
    ReadSource,
)


def direction_state(
    manifest: ProviderManifest,
    switches: LifecycleSwitchSnapshot,
    direction: Direction,
) -> DirectionState:
    if direction not in manifest.directions:
        return DirectionState(direction=direction, allowed=False, reason="not_declared")
    if switches.global_stop:
        return DirectionState(direction=direction, allowed=False, reason="global_stop")
    if direction in switches.disabled_directions:
        return DirectionState(direction=direction, allowed=False, reason="direction_disabled")
    return DirectionState(direction=direction, allowed=True, reason="enabled")


def direction_enabled(
    manifest: ProviderManifest,
    switches: LifecycleSwitchSnapshot,
    direction: Direction,
) -> bool:
    return direction_state(manifest, switches, direction).allowed


def read_source(
    manifest: ProviderManifest,
    switches: LifecycleSwitchSnapshot,
) -> ReadSource | None:
    if manifest.lifecycle is not Lifecycle.MIGRATING:
        return None
    return switches.read_source or ReadSource.LEGACY


def parity_mode(
    manifest: ProviderManifest,
    switches: LifecycleSwitchSnapshot,
) -> ParityMode | None:
    if manifest.lifecycle is not Lifecycle.MIGRATING:
        return None
    return switches.parity_mode or ParityMode.DISABLED
