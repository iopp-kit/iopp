from __future__ import annotations

from uuid import uuid4

from iopp.history.context import get_operation_context, operation_scope
from iopp.observability.context import get_operation_context as get_shared_operation_context
from iopp.observability.context import resolve_correlation_id


def test_bind_operation_context_with_shared_scope_returns_history_projection() -> None:
    subject_id = uuid4()

    with operation_scope(
        provider="acme",
        direction="push",
        operation="history.capture",
        actor="integration:acme",
        correlation_id="corr-123",
        related_ids={
            "inbox_id": 42,
            "subject_id": subject_id,
        },
    ) as scope:
        current = get_operation_context()
        shared = get_shared_operation_context()
        assert current == scope
        assert current is not None
        assert current.actor == "integration:acme"
        assert current.correlation_id == "corr-123"
        assert current.related_ids == {
            "inbox_id": "42",
            "subject_id": str(subject_id),
        }
        assert shared is not None
        assert shared.actor == "integration:acme"
        assert shared.related_ids == current.related_ids
        assert resolve_correlation_id() == "corr-123"

    assert get_operation_context() is None
