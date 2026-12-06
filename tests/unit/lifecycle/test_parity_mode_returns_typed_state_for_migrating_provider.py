from __future__ import annotations

from iopp.lifecycle import LifecycleSwitchSnapshot, ParityMode, ProviderManifest, parity_mode


def test_parity_mode_with_default_switches_returns_disabled() -> None:
    manifest = ProviderManifest(
        provider_name="example",
        lifecycle="migrating",
        directions=["parity"],
    )

    assert parity_mode(manifest, LifecycleSwitchSnapshot()) is ParityMode.DISABLED


def test_parity_mode_with_explicit_override_returns_typed_state() -> None:
    manifest = ProviderManifest(
        provider_name="example",
        lifecycle="migrating",
        directions=["parity"],
    )
    switches = LifecycleSwitchSnapshot(parity_mode=ParityMode.GATE_REQUIRED)

    assert parity_mode(manifest, switches) is ParityMode.GATE_REQUIRED


def test_parity_mode_with_non_migrating_provider_returns_none() -> None:
    manifest = ProviderManifest(
        provider_name="example",
        lifecycle="parallel",
        directions=["parity"],
    )

    assert parity_mode(manifest, LifecycleSwitchSnapshot()) is None
