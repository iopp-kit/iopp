from __future__ import annotations

from dataclasses import dataclass, field
from datetime import datetime
from enum import StrEnum
from typing import Literal

from iopp.integration.replication.state.inbox.store import InboxStore, PutResult


class ReceiveChannel(StrEnum):
    WEBHOOK = "webhook"
    FILE_DROP = "file_drop"
    STREAM = "stream"


FileDropIntegrityCheck = Literal["checksum", "signed_manifest", "trusted_path"]


@dataclass(slots=True, frozen=True)
class FileDropDescriptor:
    drop_id: str
    manifest_ref: str | None
    integrity_check: FileDropIntegrityCheck
    integrity_value: str | None
    byte_size_hint: int | None = None


@dataclass(slots=True, frozen=True)
class StreamEventDescriptor:
    partition: str
    sequence_hint: str
    event_id: str


@dataclass(slots=True, frozen=True)
class ReceiveGatingOutcome:
    allowed: bool
    blocked_reason: str | None
    lifecycle_kind: str


@dataclass(slots=True, frozen=True)
class ReceiveIntakeEnvelope:
    provider: str
    channel: ReceiveChannel
    delivery_id: str
    correlation_ref: str
    payload_ref: str
    received_at: datetime
    metadata: dict[str, str] = field(default_factory=dict)
    gating_outcome: ReceiveGatingOutcome | None = None


@dataclass(slots=True, frozen=True)
class IntakePutBlocked:
    outcome: ReceiveGatingOutcome


@dataclass(slots=True, frozen=True)
class IntakePutAccepted:
    put_result: PutResult
    row_mechanism: ReceiveChannel


IntakePutOutcome = IntakePutBlocked | IntakePutAccepted


def put_intake_envelope(
    inbox: InboxStore,
    envelope: ReceiveIntakeEnvelope,
    *,
    body: bytes,
) -> IntakePutOutcome:
    """Map a receive intake envelope onto inbox put semantics from feature **003**."""
    if envelope.gating_outcome is not None and not envelope.gating_outcome.allowed:
        return IntakePutBlocked(outcome=envelope.gating_outcome)

    put_result = inbox.put_if_new(
        envelope.provider,
        envelope.delivery_id,
        body,
        correlation_id=envelope.correlation_ref,
        receive_mechanism=envelope.channel.value,
        intake_metadata=envelope.metadata or None,
    )
    return IntakePutAccepted(put_result=put_result, row_mechanism=envelope.channel)