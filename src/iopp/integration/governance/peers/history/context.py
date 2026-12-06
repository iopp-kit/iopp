from __future__ import annotations

from collections.abc import Iterator, Mapping
from contextlib import contextmanager
from typing import Literal

from iopp.integration.governance.peers.history.models import OperationContext
from iopp.platform.observability import context as shared_context
from iopp.platform.observability.context import (
    bind_operation_context as bind_shared_operation_context,
)
from iopp.platform.observability.context import (
    clear_operation_context as clear_shared_operation_context,
)
from iopp.platform.observability.context import (
    get_operation_context as get_shared_operation_context,
)
from iopp.platform.observability.context import (
    operation_scope as shared_operation_scope,
)

Direction = Literal["pull", "receive", "push", "serve"]
ActorValidationError = shared_context.ActorValidationError
RelatedIdValidationError = shared_context.RelatedIdValidationError
parse_actor = shared_context.parse_actor
normalize_related_ids = shared_context.normalize_related_ids


def bind_operation_context(
    *,
    provider: str,
    direction: Direction,
    operation: str,
    resource: str | None = None,
    correlation_id: str | None = None,
    run_id: str | None = None,
    actor: str | None = None,
    related_ids: Mapping[str, object | None] | None = None,
) -> None:
    bind_shared_operation_context(
        provider=provider,
        direction=direction,
        operation=operation,
        resource=resource,
        correlation_id=correlation_id,
        run_id=run_id,
        actor=actor,
        related_ids=related_ids,
    )


@contextmanager
def operation_scope(
    *,
    provider: str,
    direction: Direction,
    operation: str,
    resource: str | None = None,
    correlation_id: str | None = None,
    run_id: str | None = None,
    actor: str | None = None,
    related_ids: Mapping[str, object | None] | None = None,
) -> Iterator[OperationContext | None]:
    with shared_operation_scope(
        provider=provider,
        direction=direction,
        operation=operation,
        resource=resource,
        correlation_id=correlation_id,
        run_id=run_id,
        actor=actor,
        related_ids=related_ids,
    ):
        yield get_operation_context()


def get_operation_context() -> OperationContext | None:
    scope = get_shared_operation_context()
    if scope is None or scope.actor is None:
        return None
    related_ids = dict(scope.related_ids)
    if scope.run_id is not None and "run_id" not in related_ids:
        related_ids["run_id"] = scope.run_id
    return OperationContext(
        actor=scope.actor,
        correlation_id=scope.correlation_id,
        related_ids=related_ids,
    )


def clear_operation_context() -> None:
    clear_shared_operation_context()
