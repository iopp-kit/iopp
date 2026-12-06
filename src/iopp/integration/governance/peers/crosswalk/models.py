from __future__ import annotations

from datetime import datetime
from enum import StrEnum
from uuid import UUID

from pydantic import BaseModel, ConfigDict, Field

from iopp._persistence import utcnow


class CrosswalkStatus(StrEnum):
    ACTIVE = "active"
    MERGED = "merged"
    RETIRED = "retired"


class MatchMethod(StrEnum):
    CREATED_BY_US = "created_by_us"
    DETERMINISTIC = "deterministic"
    MANUAL = "manual"
    FUZZY = "fuzzy"


class CrosswalkRow(BaseModel):
    model_config = ConfigDict(frozen=True)

    id: UUID
    provider: str
    entity: str
    scope_key: str
    external_id_kind: str = "primary"
    external_id: str
    internal_id: UUID
    status: CrosswalkStatus
    match_method: MatchMethod
    match_score: float | None = None
    matched_by: str
    matched_at: datetime
    superseded_by_id: UUID | None = None
    correlation_id: str | None = None
    updated_at: datetime = Field(default_factory=utcnow)