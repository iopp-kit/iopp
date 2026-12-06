from __future__ import annotations

from collections.abc import Iterable
from enum import StrEnum
from typing import Any, Literal

from pydantic import BaseModel, ConfigDict, Field, field_validator

from iopp.integration.governance.runtime.lifecycle.manifest import Direction, _coerce_direction

DirectionReason = Literal["not_declared", "global_stop", "direction_disabled", "enabled"]


class ReadSource(StrEnum):
    LEGACY = "legacy"
    NEW = "new"


class ParityMode(StrEnum):
    DISABLED = "disabled"
    COMPARE_ONLY = "compare_only"
    GATE_REQUIRED = "gate_required"


class LifecycleSwitchSnapshot(BaseModel):
    """Typed switch input supplied by app-owned settings or database adapters."""

    model_config = ConfigDict(extra="forbid", frozen=True)

    global_stop: bool = False
    disabled_directions: frozenset[Direction] = Field(default_factory=frozenset)
    read_source: ReadSource | None = None
    parity_mode: ParityMode | None = None

    @field_validator("disabled_directions", mode="before")
    @classmethod
    def _validate_disabled_directions(cls, value: Any) -> frozenset[Direction]:
        if value is None:
            return frozenset()
        if isinstance(value, str):
            raise ValueError("disabled_directions must be an iterable of direction values")
        if not isinstance(value, Iterable):
            raise ValueError("disabled_directions must be an iterable of direction values")
        return frozenset(_coerce_direction(item) for item in value)


class DirectionState(BaseModel):
    model_config = ConfigDict(frozen=True)

    direction: Direction
    allowed: bool
    reason: DirectionReason
