from __future__ import annotations

from datetime import UTC, datetime

from iopp.integration.directions.serve.contracts import (
    ServeCapability,
    ServeCursor,
    ServedReadOutcome,
    ServeRequestScope,
    issue_serve_cursor,
    serve_scope_fingerprint,
    serve_scope_matches,
)
from iopp.platform.observability.context import resolve_correlation_id


class ServeCursorError(ValueError):
    """Raised when cursor evaluation receives inconsistent inputs."""


def _utc_now(now: datetime | None) -> datetime:
    if now is None:
        return datetime.now(UTC)
    if now.tzinfo is None:
        return now.replace(tzinfo=UTC)
    return now.astimezone(UTC)


def _invalid_outcome(
    *,
    capability: ServeCapability,
    correlation_ref: str,
    reason: str,
) -> ServedReadOutcome:
    return ServedReadOutcome(
        status="invalid_cursor",
        records_returned=0,
        block_reason=reason,
        correlation_ref=correlation_ref,
    )


def evaluate_serve_cursor(
    *,
    capability: ServeCapability,
    cursor: ServeCursor | None = None,
    requested_scope: ServeRequestScope,
    correlation_ref: str | None = None,
    active_position_marker: str | None = None,
    now: datetime | None = None,
) -> ServedReadOutcome:
    correlation = correlation_ref or resolve_correlation_id()
    if not serve_scope_matches(capability.scope_policy, requested_scope):
        outcome_kind = capability.continuation_policy.invalid_cursor_outcome
        return _invalid_outcome(
            capability=capability,
            correlation_ref=correlation,
            reason=f"scope_mismatch:{outcome_kind}",
        )

    current_time = _utc_now(now)

    if cursor is None:
        if not capability.continuation_policy.supports_continuation:
            return ServedReadOutcome(
                status="complete",
                records_returned=0,
                correlation_ref=correlation,
            )
        next_cursor = issue_serve_cursor(
            scope=requested_scope,
            position_marker=None,
            issued_at=current_time,
            expires_at=None,
            rewind_allowed=capability.continuation_policy.supports_restart,
            terminal=False,
        )
        return ServedReadOutcome(
            status="served",
            records_returned=0,
            next_cursor=next_cursor,
            correlation_ref=correlation,
        )

    expected_fingerprint = serve_scope_fingerprint(requested_scope)
    if cursor.scope_fingerprint != expected_fingerprint:
        outcome_kind = capability.continuation_policy.invalid_cursor_outcome
        return _invalid_outcome(
            capability=capability,
            correlation_ref=correlation,
            reason=f"cursor_scope_mismatch:{outcome_kind}",
        )

    if cursor.expires_at is not None:
        expires_at = _utc_now(cursor.expires_at)
        if expires_at <= current_time:
            outcome_kind = capability.continuation_policy.invalid_cursor_outcome
            return _invalid_outcome(
                capability=capability,
                correlation_ref=correlation,
                reason=f"cursor_expired:{outcome_kind}",
            )

    if cursor.terminal:
        return ServedReadOutcome(
            status="complete",
            records_returned=0,
            correlation_ref=correlation,
        )

    if (
        active_position_marker is not None
        and cursor.position_marker is not None
        and not cursor.rewind_allowed
        and cursor.position_marker < active_position_marker
    ):
        return _invalid_outcome(
            capability=capability,
            correlation_ref=correlation,
            reason="rewind_not_allowed",
        )

    if cursor.position_marker is None or cursor.position_marker == "":
        return _invalid_outcome(
            capability=capability,
            correlation_ref=correlation,
            reason="malformed_cursor_position",
        )

    next_position = f"{cursor.position_marker}:next"
    next_cursor = issue_serve_cursor(
        scope=requested_scope,
        position_marker=next_position,
        issued_at=current_time,
        expires_at=cursor.expires_at,
        rewind_allowed=cursor.rewind_allowed,
        terminal=False,
    )
    return ServedReadOutcome(
        status="served",
        records_returned=0,
        next_cursor=next_cursor,
        correlation_ref=correlation,
    )


def mark_serve_complete(
    *,
    scope: ServeRequestScope,
    from_cursor: ServeCursor,
    issued_at: datetime | None = None,
) -> ServeCursor:
    expected = serve_scope_fingerprint(scope)
    if from_cursor.scope_fingerprint != expected:
        raise ServeCursorError("cursor scope fingerprint does not match the served scope")
    return issue_serve_cursor(
        scope=scope,
        position_marker=from_cursor.position_marker,
        issued_at=_utc_now(issued_at),
        expires_at=from_cursor.expires_at,
        rewind_allowed=from_cursor.rewind_allowed,
        terminal=True,
    )