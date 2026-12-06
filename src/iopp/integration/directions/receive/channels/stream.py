from __future__ import annotations

from datetime import UTC, datetime

from iopp.integration.directions.receive.channels.contracts import (
    ReceiveChannel,
    ReceiveIntakeEnvelope,
    StreamEventDescriptor,
)


def stream_delivery_id(provider: str, descriptor: StreamEventDescriptor) -> str:
    return f"{provider}:stream:{descriptor.partition}:{descriptor.event_id}"


def build_stream_envelope(
    *,
    provider: str,
    descriptor: StreamEventDescriptor,
    correlation_ref: str,
    payload_ref: str,
    received_at: datetime | None = None,
) -> ReceiveIntakeEnvelope:
    at = received_at if received_at is not None else datetime.now(tz=UTC)
    metadata = {
        "partition": descriptor.partition,
        "sequence_hint": descriptor.sequence_hint,
        "event_id": descriptor.event_id,
    }
    return ReceiveIntakeEnvelope(
        provider=provider,
        channel=ReceiveChannel.STREAM,
        delivery_id=stream_delivery_id(provider, descriptor),
        correlation_ref=correlation_ref,
        payload_ref=payload_ref,
        received_at=at,
        metadata=metadata,
    )


def validate_stream_descriptor(descriptor: StreamEventDescriptor) -> StreamEventDescriptor | str:
    if not descriptor.partition.strip():
        return "missing_partition"
    if not descriptor.event_id.strip():
        return "missing_event_id"
    if not descriptor.sequence_hint.strip():
        return "missing_sequence_hint"
    return descriptor