from __future__ import annotations

import contextlib
import contextvars
from collections.abc import Iterator, Mapping
from typing import Literal
from uuid import uuid4

from pydantic import BaseModel, ConfigDict, Field

_direction = Literal["pull", "receive", "push", "serve"]
_APPROVED_ACTOR_PREFIXES = frozenset(
    {
        "user",
        "integration",
        "migration",
        "system",
        "admin-shell",
    }
)


class ActorValidationError(ValueError):
    """Raised when an actor string falls outside the approved vocabulary."""


class RelatedIdValidationError(ValueError):
    """Raised when a related identifier cannot be normalized safely."""


def parse_actor(actor: str) -> str:
    normalized = actor.strip()
    if normalized != actor:
        raise ActorValidationError("actor values must not include surrounding whitespace")
    prefix, separator, value = normalized.partition(":")
    if separator != ":" or prefix not in _APPROVED_ACTOR_PREFIXES or not value:
        raise ActorValidationError(
            "actor must match one of user:, integration:, migration:, system:, admin-shell:"
        )
    if ":" in value or any(char.isspace() for char in value):
        raise ActorValidationError("actor suffix must be a single non-space token")
    return normalized


def normalize_related_ids(
    related_ids: Mapping[str, object | None] | None,
) -> dict[str, str]:
    normalized: dict[str, str] = {}
    if related_ids is None:
        return normalized
    for key, value in related_ids.items():
        normalized_key = key.strip()
        if not normalized_key:
            raise RelatedIdValidationError("related id keys must not be blank")
        if value is None:
            continue
        normalized_value = str(value).strip()
        if not normalized_value:
            raise RelatedIdValidationError(f"related id {normalized_key!r} must not be blank")
        normalized[normalized_key] = normalized_value
    return normalized


class OperationContext(BaseModel):
    model_config = ConfigDict(frozen=True)

    provider: str
    direction: _direction
    operation: str
    resource: str | None = None
    correlation_id: str
    run_id: str | None = None
    actor: str | None = None
    related_ids: dict[str, str] = Field(default_factory=dict)


_operation_context: contextvars.ContextVar[OperationContext | None] = contextvars.ContextVar(
    "iopp_operation_context",
    default=None,
)


def new_correlation_id() -> str:
    return str(uuid4())


def bind_operation_context(
    *,
    provider: str,
    direction: _direction,
    operation: str,
    resource: str | None = None,
    correlation_id: str | None = None,
    run_id: str | None = None,
    actor: str | None = None,
    related_ids: Mapping[str, object | None] | None = None,
) -> None:
    _operation_context.set(
        OperationContext(
            provider=provider,
            direction=direction,
            operation=operation,
            resource=resource,
            correlation_id=correlation_id or new_correlation_id(),
            run_id=run_id,
            actor=parse_actor(actor) if actor is not None else None,
            related_ids=normalize_related_ids(related_ids),
        )
    )


def get_operation_context() -> OperationContext | None:
    return _operation_context.get()


def clear_operation_context() -> None:
    _operation_context.set(None)


def resolve_correlation_id(explicit: str | None = None) -> str:
    if explicit:
        return explicit
    ctx = get_operation_context()
    if ctx is not None:
        return ctx.correlation_id
    return new_correlation_id()


@contextlib.contextmanager
def operation_scope(
    *,
    provider: str,
    direction: _direction,
    operation: str,
    resource: str | None = None,
    correlation_id: str | None = None,
    run_id: str | None = None,
    actor: str | None = None,
    related_ids: Mapping[str, object | None] | None = None,
) -> Iterator[OperationContext]:
    prior = _operation_context.get()
    bind_operation_context(
        provider=provider,
        direction=direction,
        operation=operation,
        resource=resource,
        correlation_id=correlation_id,
        run_id=run_id,
        actor=actor,
        related_ids=related_ids,
    )
    try:
        yield _operation_context.get()
    finally:
        if prior is None:
            clear_operation_context()
        else:
            _operation_context.set(prior)