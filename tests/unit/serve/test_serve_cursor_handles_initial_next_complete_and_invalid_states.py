from __future__ import annotations

from datetime import UTC, datetime, timedelta

from iopp.serve import (
    ServeContinuationPolicy,
    ServeCursor,
    ServeDirectionPolicy,
    ServeRequestScope,
    define_serve_capability,
    evaluate_serve_cursor,
    issue_serve_cursor,
    serve_scope_fingerprint,
)


def _capability(*, supports_continuation: bool = True) -> object:
    scope = ServeRequestScope(
        audience="partner",
        tenant_boundary="t1",
        field_set_name="events",
        auth_context_ref="cred",
    )
    return define_serve_capability(
        provider="acme",
        lifecycle="permanent",
        resource_name="events",
        scope_policy=scope,
        continuation_policy=ServeContinuationPolicy(
            mode="paginated_feed",
            supports_continuation=supports_continuation,
            supports_restart=False,
            invalid_cursor_outcome="restart_required",
        ),
        gating_policy=ServeDirectionPolicy(
            lifecycle_kind="permanent",
            direction_enabled=True,
            read_source="n/a",
            scope_allowed=True,
        ),
    )


def _scope() -> ServeRequestScope:
    return ServeRequestScope(
        audience="partner",
        tenant_boundary="t1",
        field_set_name="events",
        auth_context_ref="cred",
    )


def test_serve_cursor_when_initial_request_returns_served_state() -> None:
    capability = _capability()
    outcome = evaluate_serve_cursor(
        capability=capability,
        requested_scope=_scope(),
        correlation_ref="corr-initial",
    )

    assert outcome.status == "served"
    assert outcome.next_cursor is not None
    assert outcome.next_cursor.scope_fingerprint == serve_scope_fingerprint(_scope())


def test_serve_cursor_when_next_page_valid_returns_continuation() -> None:
    capability = _capability()
    now = datetime(2026, 1, 1, tzinfo=UTC)
    cursor = issue_serve_cursor(
        scope=_scope(),
        position_marker="001",
        issued_at=now,
        expires_at=None,
        rewind_allowed=False,
        terminal=False,
    )

    outcome = evaluate_serve_cursor(
        capability=capability,
        cursor=cursor,
        requested_scope=_scope(),
        correlation_ref="corr-next",
        now=now,
    )

    assert outcome.status == "served"
    assert outcome.next_cursor is not None
    assert outcome.next_cursor.position_marker == "001:next"


def test_serve_cursor_when_terminal_marker_returns_complete() -> None:
    capability = _capability()
    now = datetime(2026, 1, 1, tzinfo=UTC)
    cursor = issue_serve_cursor(
        scope=_scope(),
        position_marker="999",
        issued_at=now,
        expires_at=None,
        rewind_allowed=False,
        terminal=True,
    )

    outcome = evaluate_serve_cursor(
        capability=capability,
        cursor=cursor,
        requested_scope=_scope(),
        correlation_ref="corr-done",
        now=now,
    )

    assert outcome.status == "complete"
    assert outcome.next_cursor is None


def test_serve_cursor_when_expired_token_returns_invalid_cursor() -> None:
    capability = _capability()
    now = datetime(2026, 6, 1, tzinfo=UTC)
    issued = now - timedelta(hours=2)
    cursor = issue_serve_cursor(
        scope=_scope(),
        position_marker="010",
        issued_at=issued,
        expires_at=issued + timedelta(minutes=30),
        rewind_allowed=False,
        terminal=False,
    )

    outcome = evaluate_serve_cursor(
        capability=capability,
        cursor=cursor,
        requested_scope=_scope(),
        correlation_ref="corr-expired",
        now=now,
    )

    assert outcome.status == "invalid_cursor"
    assert outcome.block_reason is not None
    assert "cursor_expired" in outcome.block_reason


def test_serve_cursor_when_malformed_position_returns_invalid_cursor() -> None:
    capability = _capability()
    now = datetime(2026, 1, 1, tzinfo=UTC)
    cursor = ServeCursor(
        scope_fingerprint=serve_scope_fingerprint(_scope()),
        position_marker=None,
        issued_at=now,
        expires_at=None,
        rewind_allowed=False,
        terminal=False,
    )

    outcome = evaluate_serve_cursor(
        capability=capability,
        cursor=cursor,
        requested_scope=_scope(),
        correlation_ref="corr-malformed",
        now=now,
    )

    assert outcome.status == "invalid_cursor"
    assert outcome.block_reason == "malformed_cursor_position"


def test_serve_cursor_when_rewind_blocked_returns_invalid_cursor() -> None:
    capability = _capability()
    now = datetime(2026, 1, 1, tzinfo=UTC)
    cursor = issue_serve_cursor(
        scope=_scope(),
        position_marker="050",
        issued_at=now,
        expires_at=None,
        rewind_allowed=False,
        terminal=False,
    )

    outcome = evaluate_serve_cursor(
        capability=capability,
        cursor=cursor,
        requested_scope=_scope(),
        active_position_marker="100",
        correlation_ref="corr-rewind",
        now=now,
    )

    assert outcome.status == "invalid_cursor"
    assert outcome.block_reason == "rewind_not_allowed"


def test_serve_cursor_when_scope_mismatch_returns_invalid_cursor() -> None:
    capability = _capability()
    mismatched = ServeRequestScope(
        audience="partner",
        tenant_boundary="other-tenant",
        field_set_name="events",
        auth_context_ref="cred",
    )

    outcome = evaluate_serve_cursor(
        capability=capability,
        requested_scope=mismatched,
        correlation_ref="corr-scope",
    )

    assert outcome.status == "invalid_cursor"
    assert outcome.block_reason is not None
    assert "scope_mismatch" in outcome.block_reason