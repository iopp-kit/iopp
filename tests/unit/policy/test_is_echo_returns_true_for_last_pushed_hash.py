from __future__ import annotations

from iopp.policy.sync_state import content_hash, is_echo

from ._helpers import SyncStateStub


def test_is_echo_with_last_pushed_hash_match_returns_true() -> None:
    payload = {"name": "Acme", "status": "active"}
    sync_state = SyncStateStub(last_pushed_hash=content_hash(payload))

    assert is_echo(sync_state, payload) is True
