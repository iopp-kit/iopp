from __future__ import annotations

from uuid import uuid4

from iopp.platform.observability.context import operation_scope, resolve_correlation_id


def pull_operation_scope(
    *,
    provider: str,
    resource: str,
    correlation_id: str | None = None,
    run_id: str | None = None,
):
    correlation_id = resolve_correlation_id(correlation_id)
    return operation_scope(
        provider=provider,
        direction="pull",
        operation=f"pull.{resource}",
        resource=resource,
        correlation_id=correlation_id,
        run_id=run_id or str(uuid4()),
    )