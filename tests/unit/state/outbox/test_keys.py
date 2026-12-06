from __future__ import annotations

from uuid import UUID

from iopp.state.outbox import derive_idempotency_key


def test_keys_with_idempotency_keys_are_deterministic_from_uuid_only_reports_result() -> None:
    entry_id = UUID("12345678-1234-5678-1234-567812345678")

    left = derive_idempotency_key(entry_id)
    right = derive_idempotency_key(entry_id)

    assert left == right
    assert left.startswith("iopp-")
