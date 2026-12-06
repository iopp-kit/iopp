from __future__ import annotations

from uuid import uuid4


def ensure_correlation_id(correlation_id: str | None) -> str:
    if correlation_id is not None and correlation_id.strip():
        return correlation_id
    return str(uuid4())