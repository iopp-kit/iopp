from __future__ import annotations

from iopp.lifecycle import Direction, LifecycleSwitchSnapshot, ProviderManifest, direction_state


def test_direction_state_with_undeclared_direction_returns_not_declared() -> None:
    manifest = ProviderManifest(
        provider_name="example",
        lifecycle="parallel",
        directions=["pull", "receive"],
    )

    state = direction_state(manifest, LifecycleSwitchSnapshot(), Direction.PUSH)

    assert state.allowed is False
    assert state.reason == "not_declared"
