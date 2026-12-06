from __future__ import annotations

from iopp.lifecycle import (
    Direction,
    LifecycleSwitchSnapshot,
    ProviderManifest,
    direction_enabled,
    direction_state,
)


def _manifest() -> ProviderManifest:
    return ProviderManifest(
        provider_name="example",
        lifecycle="migrating",
        directions=["pull", "push", "parity"],
    )


def test_direction_state_with_declared_direction_returns_enabled() -> None:
    state = direction_state(_manifest(), LifecycleSwitchSnapshot(), Direction.PULL)

    assert state.allowed is True
    assert state.reason == "enabled"


def test_direction_state_with_global_stop_returns_disabled() -> None:
    state = direction_state(
        _manifest(),
        LifecycleSwitchSnapshot(global_stop=True),
        Direction.PUSH,
    )

    assert state.allowed is False
    assert state.reason == "global_stop"


def test_direction_state_with_disabled_direction_returns_disabled() -> None:
    state = direction_state(
        _manifest(),
        LifecycleSwitchSnapshot(disabled_directions=[Direction.PARITY]),
        Direction.PARITY,
    )

    assert state.allowed is False
    assert state.reason == "direction_disabled"


def test_direction_state_with_enabled_direction_returns_true() -> None:
    allowed = direction_enabled(_manifest(), LifecycleSwitchSnapshot(), Direction.PUSH)

    assert allowed is True
