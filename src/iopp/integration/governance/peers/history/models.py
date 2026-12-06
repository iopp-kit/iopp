from __future__ import annotations

from datetime import UTC, datetime
from enum import StrEnum

from pydantic import BaseModel, ConfigDict, Field


def _utcnow() -> datetime:
    return datetime.now(tz=UTC)


class HistoryEventType(StrEnum):
    CREATE = "create"
    UPDATE = "update"
    DELETE = "delete"
    ARCHIVE = "archive"
    ERASURE = "erasure"


class ProtectedFieldMode(StrEnum):
    MASK = "mask"
    HASH = "hash"
    ENCRYPT = "encrypt"
    CHANGED_ONLY = "changed-only"


class OperationContext(BaseModel):
    model_config = ConfigDict(frozen=True)

    actor: str
    correlation_id: str
    related_ids: dict[str, str] = Field(default_factory=dict)


class HistoryEvent(BaseModel):
    model_config = ConfigDict(frozen=True)

    model_name: str
    event_type: HistoryEventType
    context: OperationContext | None = None
    old_summary: dict[str, str] | None = None
    new_summary: dict[str, str] | None = None
    diff_summary: dict[str, str] | None = None
    created_at: datetime = Field(default_factory=_utcnow)


class RetentionClass(BaseModel):
    model_config = ConfigDict(frozen=True)

    name: str
    hot_days: int = Field(ge=0)
    archive_required: bool
    protected_field_mode: ProtectedFieldMode


class HistoryArchiveManifest(BaseModel):
    model_config = ConfigDict(frozen=True)

    retention_class: str
    table_name: str
    exported_at: datetime = Field(default_factory=_utcnow)
    checksum_ref: str
    object_ref: str


class RetentionDecision(BaseModel):
    model_config = ConfigDict(frozen=True)

    table_name: str
    retention_class: RetentionClass
    hot_window_days: int = Field(ge=0)
    archive_required: bool
    protected_field_mode: ProtectedFieldMode
    manifest: HistoryArchiveManifest | None = None


class ErasurePlan(BaseModel):
    model_config = ConfigDict(frozen=True)

    subject_id: str
    live_actions: tuple[str, ...] = Field(default_factory=tuple)
    history_actions: tuple[str, ...] = Field(default_factory=tuple)
    store_hooks: tuple[str, ...] = Field(default_factory=tuple)
    retention_override_reason: str | None = None
    recorded_event: HistoryEvent


class AdapterChoice(BaseModel):
    model_config = ConfigDict(frozen=True)

    preferred: str
    compatibility_gate: str
    fallback_order: tuple[str, ...] = Field(default_factory=tuple)
