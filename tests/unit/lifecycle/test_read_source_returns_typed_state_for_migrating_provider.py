from __future__ import annotations

from iopp.lifecycle import LifecycleSwitchSnapshot, ProviderManifest, ReadSource, read_source


def test_read_source_with_default_switches_returns_legacy() -> None:
    manifest = ProviderManifest(
        provider_name="example",
        lifecycle="migrating",
        directions=["serve"],
    )

    assert read_source(manifest, LifecycleSwitchSnapshot()) is ReadSource.LEGACY


def test_read_source_with_explicit_override_returns_typed_state() -> None:
    manifest = ProviderManifest(
        provider_name="example",
        lifecycle="migrating",
        directions=["serve"],
    )
    switches = LifecycleSwitchSnapshot(read_source=ReadSource.NEW)

    assert read_source(manifest, switches) is ReadSource.NEW


def test_read_source_with_non_migrating_provider_returns_none() -> None:
    manifest = ProviderManifest(
        provider_name="example",
        lifecycle="permanent",
        directions=["serve"],
    )

    assert read_source(manifest, LifecycleSwitchSnapshot()) is None
