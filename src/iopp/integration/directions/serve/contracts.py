from __future__ import annotations

import hashlib
from datetime import datetime
from typing import Literal

from pydantic import BaseModel, ConfigDict, Field, field_validator, model_validator

from iopp.integration.governance.peers.migration.phases import (
    LifecycleKind,
    validate_lifecycle_kind,
)

ServeDirection = Literal["serve"]
ServeOutcomeStatus = Literal[
    "served",
    "complete",
    "throttled",
    "blocked_direction",
    "invalid_cursor",
]
ServePattern = Literal["paginated_feed", "export_window"]
InvalidCursorOutcome = Literal["restart_required", "request_rejected"]

_PUSH_SHAPED_MARKERS = frozenset({"push", "outbox", "idempotency_key", "write_outbox"})


class ServeRequestScope(BaseModel):
    model_config = ConfigDict(extra="forbid", frozen=True)

    audience: str = Field(min_length=1)
    tenant_boundary: str = Field(min_length=1)
    resource_filter: str | None = None
    field_set_name: str = Field(min_length=1)
    auth_context_ref: str = Field(min_length=1)
    max_window: str | None = None


class ServeContinuationPolicy(BaseModel):
    model_config = ConfigDict(extra="forbid", frozen=True)

    mode: ServePattern
    supports_continuation: bool
    supports_restart: bool
    invalid_cursor_outcome: InvalidCursorOutcome
    max_page_size_hint: int | None = Field(default=None, ge=1)

    @model_validator(mode="after")
    def _continuation_requires_mode(self) -> ServeContinuationPolicy:
        if self.supports_continuation and self.mode not in {"paginated_feed", "export_window"}:
            raise ValueError("supports_continuation requires a known serve pattern")
        return self


class ServeDirectionPolicy(BaseModel):
    model_config = ConfigDict(extra="forbid", frozen=True)

    lifecycle_kind: LifecycleKind
    direction_enabled: bool
    read_source: str
    scope_allowed: bool
    rate_budget_name: str | None = None
    blocked_reason: str | None = None


class ServeCursor(BaseModel):
    model_config = ConfigDict(extra="forbid", frozen=True)

    scope_fingerprint: str = Field(min_length=1)
    position_marker: str | None = None
    issued_at: datetime
    expires_at: datetime | None = None
    rewind_allowed: bool = False
    terminal: bool = False


class ServeCapability(BaseModel):
    model_config = ConfigDict(extra="forbid", frozen=True)

    provider: str = Field(min_length=1)
    lifecycle: LifecycleKind
    direction: ServeDirection = "serve"
    resource_name: str = Field(min_length=1)
    scope_policy: ServeRequestScope
    continuation_policy: ServeContinuationPolicy
    gating_policy: ServeDirectionPolicy

    @field_validator("provider", "resource_name", mode="before")
    @classmethod
    def _strip_required_strings(cls, value: object) -> object:
        if isinstance(value, str):
            normalized = value.strip()
            if not normalized:
                raise ValueError("value must not be blank")
            return normalized
        return value


class ServedReadOutcome(BaseModel):
    model_config = ConfigDict(extra="forbid", frozen=True)

    status: ServeOutcomeStatus
    records_returned: int = Field(ge=0)
    next_cursor: ServeCursor | None = None
    block_reason: str | None = None
    correlation_ref: str = Field(min_length=1)


def serve_scope_fingerprint(scope: ServeRequestScope) -> str:
    payload = "|".join(
        (
            scope.audience.strip(),
            scope.tenant_boundary.strip(),
            (scope.resource_filter or "").strip(),
            scope.field_set_name.strip(),
            scope.auth_context_ref.strip(),
            (scope.max_window or "").strip(),
        )
    )
    return hashlib.sha256(payload.encode("utf-8")).hexdigest()


def serve_scope_matches(policy: ServeRequestScope, request: ServeRequestScope) -> bool:
    return serve_scope_fingerprint(policy) == serve_scope_fingerprint(request)


class ServeConfigurationError(ValueError):
    """Raised when a serve capability violates shared serve-versus-push boundaries."""


def _reject_push_shaped_text(value: str, *, field_name: str) -> None:
    normalized = value.strip().lower()
    for marker in _PUSH_SHAPED_MARKERS:
        if marker in normalized:
            raise ServeConfigurationError(
                f"{field_name} must not encode push or outbox assumptions for serve reads"
            )


def define_serve_capability(
    *,
    provider: str,
    lifecycle: LifecycleKind | str,
    resource_name: str,
    scope_policy: ServeRequestScope,
    continuation_policy: ServeContinuationPolicy,
    gating_policy: ServeDirectionPolicy,
) -> ServeCapability:
    lifecycle_kind = validate_lifecycle_kind(lifecycle)
    _reject_push_shaped_text(resource_name, field_name="resource_name")
    _reject_push_shaped_text(scope_policy.field_set_name, field_name="scope_policy.field_set_name")
    if gating_policy.lifecycle_kind != lifecycle_kind:
        raise ServeConfigurationError(
            "gating_policy.lifecycle_kind must match the declared serve lifecycle"
        )
    capability = ServeCapability(
        provider=provider.strip(),
        lifecycle=lifecycle_kind,
        resource_name=resource_name.strip(),
        scope_policy=scope_policy,
        continuation_policy=continuation_policy,
        gating_policy=gating_policy,
    )
    if capability.direction != "serve":
        raise ServeConfigurationError("serve capabilities must declare direction='serve'")
    return capability


def issue_serve_cursor(
    *,
    scope: ServeRequestScope,
    position_marker: str | None,
    issued_at: datetime,
    expires_at: datetime | None,
    rewind_allowed: bool,
    terminal: bool,
) -> ServeCursor:
    return ServeCursor(
        scope_fingerprint=serve_scope_fingerprint(scope),
        position_marker=position_marker,
        issued_at=issued_at,
        expires_at=expires_at,
        rewind_allowed=rewind_allowed,
        terminal=terminal,
    )