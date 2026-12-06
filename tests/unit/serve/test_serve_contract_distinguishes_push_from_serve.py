from __future__ import annotations

import pytest

from iopp.lifecycle import Direction
from iopp.serve import (
    ServeConfigurationError,
    ServeContinuationPolicy,
    ServeDirectionPolicy,
    ServeRequestScope,
    define_serve_capability,
)


def _scope() -> ServeRequestScope:
    return ServeRequestScope(
        audience="partner polling",
        tenant_boundary="tenant-a",
        field_set_name="invoices_export",
        auth_context_ref="app:credential-ref-1",
    )


def _gating(*, lifecycle: str = "permanent") -> ServeDirectionPolicy:
    return ServeDirectionPolicy(
        lifecycle_kind=lifecycle,
        direction_enabled=True,
        read_source="n/a",
        scope_allowed=True,
    )


def test_serve_capability_with_valid_declaration_returns_serve_direction() -> None:
    capability = define_serve_capability(
        provider="acme",
        lifecycle="permanent",
        resource_name="invoice_feed",
        scope_policy=_scope(),
        continuation_policy=ServeContinuationPolicy(
            mode="paginated_feed",
            supports_continuation=True,
            supports_restart=False,
            invalid_cursor_outcome="restart_required",
        ),
        gating_policy=_gating(),
    )

    assert capability.direction == "serve"
    assert capability.direction != Direction.PUSH.value


def test_serve_capability_with_push_shaped_name_raises_error() -> None:
    with pytest.raises(ServeConfigurationError):
        define_serve_capability(
            provider="acme",
            lifecycle="permanent",
            resource_name="push_outbox_stream",
            scope_policy=_scope(),
            continuation_policy=ServeContinuationPolicy(
                mode="export_window",
                supports_continuation=False,
                supports_restart=True,
                invalid_cursor_outcome="request_rejected",
            ),
            gating_policy=_gating(),
        )


def test_serve_capability_with_mismatched_gating_raises_error() -> None:
    with pytest.raises(ServeConfigurationError):
        define_serve_capability(
            provider="acme",
            lifecycle="parallel",
            resource_name="contacts",
            scope_policy=_scope(),
            continuation_policy=ServeContinuationPolicy(
                mode="paginated_feed",
                supports_continuation=True,
                supports_restart=False,
                invalid_cursor_outcome="restart_required",
            ),
            gating_policy=_gating(lifecycle="permanent"),
        )