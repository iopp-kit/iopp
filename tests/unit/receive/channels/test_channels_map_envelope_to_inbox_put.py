from __future__ import annotations

from pathlib import Path

from iopp.receive.channels import (
    IntakePutAccepted,
    ReceiveChannel,
    StreamEventDescriptor,
    build_stream_envelope,
    put_intake_envelope,
)
from iopp.state.inbox.store import InboxStore, PutStatus


def test_channels_when_envelope_put_maps_inbox_fields(tmp_path: Path) -> None:
    store = InboxStore.from_url(f"sqlite:///{tmp_path / 'map.db'}")
    envelope = build_stream_envelope(
        provider="acme",
        descriptor=StreamEventDescriptor(
            partition="billing",
            sequence_hint="55",
            event_id="inv-22",
        ),
        correlation_ref="corr-map",
        payload_ref="storage://events/inv-22",
    )
    outcome = put_intake_envelope(store, envelope, body=b'{"invoice":22}')
    assert isinstance(outcome, IntakePutAccepted)
    assert outcome.row_mechanism is ReceiveChannel.STREAM
    assert outcome.put_result.status is PutStatus.CREATED
    row = store.get(outcome.put_result.row_id or "")
    assert row is not None
    assert row.correlation_id == "corr-map"
    assert row.receive_mechanism == "stream"
    assert row.intake_metadata == {
        "partition": "billing",
        "sequence_hint": "55",
        "event_id": "inv-22",
    }