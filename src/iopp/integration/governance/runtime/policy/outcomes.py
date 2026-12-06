from __future__ import annotations

from typing import Literal

from pydantic import BaseModel, ConfigDict, Field

from iopp.integration.governance.runtime.policy.models import ConflictMode, Operation


class Allowed(BaseModel):
    model_config = ConfigDict(frozen=True)

    kind: Literal["allowed"] = "allowed"
    fields: dict[str, object] = Field(default_factory=dict)
    operation: Operation | None = None
    effective_operation: Operation | None = None
    reason: str | None = None


class Dropped(BaseModel):
    model_config = ConfigDict(frozen=True)

    kind: Literal["dropped"] = "dropped"
    allowed_fields: dict[str, object] = Field(default_factory=dict)
    fields: tuple[str, ...] = ()
    reason: str


class Blocked(BaseModel):
    model_config = ConfigDict(frozen=True)

    kind: Literal["blocked"] = "blocked"
    allowed_fields: dict[str, object] = Field(default_factory=dict)
    operation: Operation | None = None
    fields: tuple[str, ...] = ()
    reason: str


class Echo(BaseModel):
    model_config = ConfigDict(frozen=True)

    kind: Literal["echo"] = "echo"
    content_hash: str
    reason: str = "incoming payload matches last pushed hash"


class Conflict(BaseModel):
    model_config = ConfigDict(frozen=True)

    kind: Literal["conflict"] = "conflict"
    allowed_fields: dict[str, object] = Field(default_factory=dict)
    fields: tuple[str, ...] = ()
    conflict_mode: ConflictMode | None = None
    operation: Operation | None = None
    reason: str


PolicyOutcome = Allowed | Dropped | Blocked | Echo | Conflict
