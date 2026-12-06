from __future__ import annotations

from dataclasses import dataclass
from datetime import UTC, datetime

from iopp.integration.directions.receive.channels.contracts import (
    FileDropDescriptor,
    ReceiveChannel,
    ReceiveIntakeEnvelope,
)


@dataclass(slots=True, frozen=True)
class FileDropIntegrityFailure:
    reason: str


FileDropValidationOutcome = FileDropDescriptor | FileDropIntegrityFailure


@dataclass(slots=True, frozen=True)
class FileDropIntakeReady:
    envelope: ReceiveIntakeEnvelope


FileDropIntakeOutcome = FileDropIntegrityFailure | FileDropIntakeReady


def validate_file_drop_descriptor(
    descriptor: FileDropDescriptor,
    *,
    computed_checksum: str | None = None,
) -> FileDropValidationOutcome:
    if descriptor.integrity_check == "checksum":
        if not descriptor.integrity_value:
            return FileDropIntegrityFailure(reason="missing_checksum_value")
        if computed_checksum is None:
            return FileDropIntegrityFailure(reason="missing_computed_checksum")
        if descriptor.integrity_value != computed_checksum:
            return FileDropIntegrityFailure(reason="checksum_mismatch")
    elif descriptor.integrity_check == "signed_manifest":
        if not descriptor.integrity_value:
            return FileDropIntegrityFailure(reason="missing_signature_reference")
        if descriptor.manifest_ref is None:
            return FileDropIntegrityFailure(reason="missing_manifest_ref")
    elif descriptor.integrity_check == "trusted_path":
        if not descriptor.drop_id:
            return FileDropIntegrityFailure(reason="missing_drop_id")
    return descriptor


def file_drop_delivery_id(provider: str, descriptor: FileDropDescriptor) -> str:
    manifest_part = descriptor.manifest_ref or "no-manifest"
    return f"{provider}:file_drop:{descriptor.drop_id}:{manifest_part}"


def build_file_drop_envelope(
    *,
    provider: str,
    descriptor: FileDropDescriptor,
    correlation_ref: str,
    payload_ref: str,
    received_at: datetime | None = None,
) -> ReceiveIntakeEnvelope:
    at = received_at if received_at is not None else datetime.now(tz=UTC)
    metadata: dict[str, str] = {
        "drop_id": descriptor.drop_id,
        "integrity_check": descriptor.integrity_check,
    }
    if descriptor.manifest_ref is not None:
        metadata["manifest_ref"] = descriptor.manifest_ref
    if descriptor.integrity_value is not None:
        metadata["integrity_value"] = descriptor.integrity_value
    if descriptor.byte_size_hint is not None:
        metadata["byte_size_hint"] = str(descriptor.byte_size_hint)

    return ReceiveIntakeEnvelope(
        provider=provider,
        channel=ReceiveChannel.FILE_DROP,
        delivery_id=file_drop_delivery_id(provider, descriptor),
        correlation_ref=correlation_ref,
        payload_ref=payload_ref,
        received_at=at,
        metadata=metadata,
    )


def prepare_file_drop_intake(
    *,
    provider: str,
    descriptor: FileDropDescriptor,
    correlation_ref: str,
    payload_ref: str,
    computed_checksum: str | None = None,
) -> FileDropIntakeOutcome:
    validated = validate_file_drop_descriptor(descriptor, computed_checksum=computed_checksum)
    if isinstance(validated, FileDropIntegrityFailure):
        return validated
    return FileDropIntakeReady(
        envelope=build_file_drop_envelope(
            provider=provider,
            descriptor=validated,
            correlation_ref=correlation_ref,
            payload_ref=payload_ref,
        )
    )