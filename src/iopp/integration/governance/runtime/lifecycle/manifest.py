from __future__ import annotations

from collections.abc import Iterable
from enum import StrEnum
from typing import Any

from pydantic import BaseModel, ConfigDict, Field, field_validator


class Lifecycle(StrEnum):
    MIGRATING = "migrating"
    PARALLEL = "parallel"
    PERMANENT = "permanent"


class Direction(StrEnum):
    PULL = "pull"
    RECEIVE = "receive"
    PUSH = "push"
    SERVE = "serve"
    PARITY = "parity"


_VALID_LIFECYCLES: dict[str, Lifecycle] = {item.value: item for item in Lifecycle}
_VALID_DIRECTIONS: dict[str, Direction] = {item.value: item for item in Direction}


def _coerce_lifecycle(value: Lifecycle | str) -> Lifecycle:
    if isinstance(value, Lifecycle):
        return value
    if isinstance(value, str):
        normalized = value.strip().lower()
        if normalized in _VALID_LIFECYCLES:
            return _VALID_LIFECYCLES[normalized]
    raise ValueError(f"unknown lifecycle {value!r}")


def _coerce_direction(value: Direction | str) -> Direction:
    if isinstance(value, Direction):
        return value
    if isinstance(value, str):
        normalized = value.strip().lower()
        if normalized in _VALID_DIRECTIONS:
            return _VALID_DIRECTIONS[normalized]
    raise ValueError(f"unknown direction {value!r}")


class ProviderManifest(BaseModel):
    """Validated lifecycle declaration loaded from a provider manifest module."""

    model_config = ConfigDict(extra="forbid", frozen=True)

    provider_name: str = Field(min_length=1)
    lifecycle: Lifecycle
    directions: frozenset[Direction]
    special_category: bool = False

    @field_validator("provider_name")
    @classmethod
    def _validate_provider_name(cls, value: str) -> str:
        normalized = value.strip()
        if not normalized:
            raise ValueError("provider_name must not be blank")
        return normalized

    @field_validator("lifecycle", mode="before")
    @classmethod
    def _validate_lifecycle(cls, value: Lifecycle | str) -> Lifecycle:
        return _coerce_lifecycle(value)

    @field_validator("directions", mode="before")
    @classmethod
    def _validate_directions(cls, value: Any) -> frozenset[Direction]:
        if isinstance(value, str):
            raise ValueError("directions must be an iterable of direction values")
        if not isinstance(value, Iterable):
            raise ValueError("directions must be an iterable of direction values")

        parsed: list[Direction] = []
        seen: set[str] = set()
        duplicates: set[str] = set()
        for item in value:
            direction = _coerce_direction(item)
            if direction.value in seen:
                duplicates.add(direction.value)
            seen.add(direction.value)
            parsed.append(direction)

        if duplicates:
            raise ValueError(f"duplicate directions: {sorted(duplicates)}")

        return frozenset(parsed)
