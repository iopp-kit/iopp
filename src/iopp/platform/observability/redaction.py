from __future__ import annotations

import hashlib
from dataclasses import dataclass, field
from typing import Any


@dataclass(frozen=True, slots=True)
class RedactionPolicy:
    denied_keys: frozenset[str] = field(
        default_factory=lambda: frozenset(
            {
                "authorization",
                "cookie",
                "password",
                "email",
                "body",
                "payload",
                "request",
                "response",
                "token",
                "secret",
            }
        )
    )
    hash_keys: frozenset[str] = frozenset()


def redact_event_dict(event_dict: dict[str, Any], policy: RedactionPolicy) -> dict[str, Any]:
    redacted: dict[str, Any] = {}
    for key, value in event_dict.items():
        lowered = key.lower()
        if lowered in policy.denied_keys:
            continue
        if lowered in policy.hash_keys and isinstance(value, str):
            redacted[key] = hashlib.sha256(value.encode("utf-8")).hexdigest()[:16]
            continue
        redacted[key] = value
    return redacted