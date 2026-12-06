from __future__ import annotations

from pathlib import Path

from iopp.lifecycle.switches import LifecycleSwitchSnapshot
from iopp.receive.channels import (
    FileDropDescriptor,
    IntakePutBlocked,
    build_file_drop_envelope,
    envelope_with_gating,
    evaluate_receive_direction,
    put_intake_envelope,
)
from iopp.state.inbox.store import InboxStore

from iopp.lifecycle import Direction, Lifecycle, ProviderManifest


def test_channels_when_receive_disabled_blocks_enqueue(tmp_path: Path) -> None:
    store = InboxStore.from_url(f"sqlite:///{tmp_path / 'gating.db'}")
    manifest = ProviderManifest(
        provider_name="acme",
        lifecycle=Lifecycle.PERMANENT,
        directions=frozenset({Direction.PULL}),
    )
    outcome = evaluate_receive_direction(manifest, LifecycleSwitchSnapshot())
    assert outcome.allowed is False
    assert outcome.blocked_reason == "direction_blocked:not_declared"

    envelope = build_file_drop_envelope(
        provider="acme",
        descriptor=FileDropDescriptor(
            drop_id="d1",
            manifest_ref=None,
            integrity_check="trusted_path",
            integrity_value=None,
        ),
        correlation_ref="corr-gate",
        payload_ref="storage://drops/d1",
    )
    blocked_envelope = envelope_with_gating(envelope, outcome)
    put_outcome = put_intake_envelope(store, blocked_envelope, body=b"{}")
    assert isinstance(put_outcome, IntakePutBlocked)
    assert put_outcome.outcome.blocked_reason == "direction_blocked:not_declared"


def test_channels_when_switch_disables_receive_blocks_enqueue(tmp_path: Path) -> None:
    store = InboxStore.from_url(f"sqlite:///{tmp_path / 'gating-switch.db'}")
    manifest = ProviderManifest(
        provider_name="acme",
        lifecycle=Lifecycle.PERMANENT,
        directions=frozenset({Direction.RECEIVE}),
    )
    switches = LifecycleSwitchSnapshot(disabled_directions=frozenset({Direction.RECEIVE}))
    outcome = evaluate_receive_direction(manifest, switches)
    assert outcome.allowed is False
    envelope = build_file_drop_envelope(
        provider="acme",
        descriptor=FileDropDescriptor(
            drop_id="d2",
            manifest_ref=None,
            integrity_check="trusted_path",
            integrity_value=None,
        ),
        correlation_ref="corr-gate-2",
        payload_ref="storage://drops/d2",
    )
    put_outcome = put_intake_envelope(store, envelope_with_gating(envelope, outcome), body=b"{}")
    assert isinstance(put_outcome, IntakePutBlocked)