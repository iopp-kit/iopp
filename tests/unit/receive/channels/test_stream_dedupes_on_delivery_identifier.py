from __future__ import annotations

from pathlib import Path

from iopp.receive.channels import (
    IntakePutAccepted,
    StreamEventDescriptor,
    build_stream_envelope,
    put_intake_envelope,
)
from iopp.state.inbox.store import InboxProcessingState, InboxStore, PutStatus


def test_stream_when_delivery_id_repeated_flags_duplicate(tmp_path: Path) -> None:
    store = InboxStore.from_url(f"sqlite:///{tmp_path / 'stream.db'}")
    descriptor = StreamEventDescriptor(
        partition="orders",
        sequence_hint="1042",
        event_id="evt-9",
    )
    envelope = build_stream_envelope(
        provider="acme",
        descriptor=descriptor,
        correlation_ref="corr-stream",
        payload_ref="inline://payload",
    )
    body = b'{"type":"order.created"}'
    first = put_intake_envelope(store, envelope, body=body)
    second = put_intake_envelope(store, envelope, body=body)
    assert isinstance(first, IntakePutAccepted)
    assert isinstance(second, IntakePutAccepted)
    assert first.put_result.status is PutStatus.CREATED
    assert second.put_result.status is PutStatus.DUPLICATE
    assert second.put_result.processing_state is InboxProcessingState.IGNORED_DUPLICATE


def test_stream_when_sequence_hint_differs_keeps_delivery_id(tmp_path: Path) -> None:
    store = InboxStore.from_url(f"sqlite:///{tmp_path / 'stream-seq.db'}")
    base = StreamEventDescriptor(partition="orders", sequence_hint="100", event_id="evt-1")
    envelope_a = build_stream_envelope(
        provider="acme",
        descriptor=base,
        correlation_ref="corr-a",
        payload_ref="ref-a",
    )
    envelope_b = build_stream_envelope(
        provider="acme",
        descriptor=StreamEventDescriptor(
            partition=base.partition,
            sequence_hint="99",
            event_id=base.event_id,
        ),
        correlation_ref="corr-b",
        payload_ref="ref-b",
    )
    assert envelope_a.delivery_id == envelope_b.delivery_id
    assert envelope_a.metadata["sequence_hint"] == "100"
    assert envelope_b.metadata["sequence_hint"] == "99"
    put_intake_envelope(store, envelope_a, body=b"{}")
    second = put_intake_envelope(store, envelope_b, body=b"{}")
    assert isinstance(second, IntakePutAccepted)
    assert second.put_result.status is PutStatus.DUPLICATE