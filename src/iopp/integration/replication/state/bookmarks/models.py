from __future__ import annotations

from dataclasses import dataclass, field
from datetime import UTC, datetime, timedelta
from enum import StrEnum
from typing import Any
from uuid import UUID, uuid4

from pydantic import BaseModel, ConfigDict


class BookmarkMode(StrEnum):
    INCREMENTAL = "incremental"
    BACKFILL = "backfill"


class Bookmark(BaseModel):
    """Durable checkpoint for a provider/resource stream.

    Lower-bound semantics are inclusive: pull services should refetch records at or
    after the bookmark minus the overlap window for the resource.
    """

    model_config = ConfigDict(frozen=True)

    provider: str
    resource: str
    mode: BookmarkMode
    position: Any
    overlap: timedelta
    last_success_at: datetime
    updated_at: datetime


@dataclass(slots=True, frozen=True)
class PullRun:
    run_id: UUID = field(default_factory=uuid4)
    correlation_id: str = ""
    provider: str = ""
    resource: str = ""
    started_at: datetime = field(default_factory=lambda: datetime.now(tz=UTC))


@dataclass(slots=True, frozen=True)
class ReplicationBound:
    value: Any
    inclusive: bool = True
