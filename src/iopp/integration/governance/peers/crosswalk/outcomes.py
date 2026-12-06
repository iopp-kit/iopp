from __future__ import annotations

from typing import Literal
from uuid import UUID

from pydantic import BaseModel, ConfigDict


class Found(BaseModel):
    model_config = ConfigDict(frozen=True)

    kind: Literal["found"] = "found"
    internal_id: UUID


class NotFound(BaseModel):
    model_config = ConfigDict(frozen=True)

    kind: Literal["not_found"] = "not_found"
    external_id: str | None = None


class PolicyBlocked(BaseModel):
    model_config = ConfigDict(frozen=True)

    kind: Literal["policy_blocked"] = "policy_blocked"
    reason: str


ResolutionOutcome = Found | NotFound | PolicyBlocked