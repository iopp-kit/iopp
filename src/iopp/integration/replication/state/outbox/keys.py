from __future__ import annotations

from hashlib import sha256
from uuid import UUID


def derive_idempotency_key(entry_id: UUID) -> str:
    digest = sha256(entry_id.hex.encode("ascii")).hexdigest()
    return f"iopp-{digest}"
