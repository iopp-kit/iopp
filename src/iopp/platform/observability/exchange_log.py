"""Vendor API exchange log types (feature 420 subset; pure, no Django)."""

from __future__ import annotations

from dataclasses import dataclass, field
from typing import Any, Literal

ExchangeDirection = Literal["pull", "push", "receive"]

ExchangeOutcome = Literal[
    "succeeded",
    "failed",
    "refused_before_send",
    "not_permitted",
    "partial",
]


@dataclass(frozen=True, slots=True)
class ExchangeLogRecord:
    integration_id: str
    direction: ExchangeDirection
    operation_id: str
    outcome: ExchangeOutcome
    http_status: int | None = None
    source_id: str | None = None
    duration_ms: int | None = None
    tenant_id: str | None = None
    extra_summary: dict[str, Any] = field(default_factory=dict)


def build_safe_summary(raw: dict[str, Any], allowed_keys: frozenset[str]) -> dict[str, Any]:
    """Return only allow-listed summary keys (no credentials or unreviewed PHI fields)."""
    out: dict[str, Any] = {}
    for key in allowed_keys:
        if key in raw:
            value = raw[key]
            if value is not None:
                out[key] = value
    return out


__all__ = [
    "ExchangeDirection",
    "ExchangeLogRecord",
    "ExchangeOutcome",
    "build_safe_summary",
]