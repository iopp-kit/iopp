from __future__ import annotations

from iopp.policy.sync_state import should_push

from ._helpers import SyncStateStub


def test_should_push_with_integration_actor_returns_false() -> None:
    sync_state = SyncStateStub(last_pulled_hash="different")

    assert should_push(sync_state, {"name": "Acme"}, "integration:sample", "sample") is False
