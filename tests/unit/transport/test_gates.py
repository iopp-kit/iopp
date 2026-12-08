from __future__ import annotations

import pytest

from iopp.transport import WriteRefusedError, host_or_disabled_write_gate


def test_gates_when_live_host_blocked_raises_refused() -> None:
    gate = host_or_disabled_write_gate(
        base_url="https://easy.dispolive.de",
        writes_enabled=True,
        blocked_hosts=frozenset({"easy.dispolive.de"}),
    )
    with pytest.raises(WriteRefusedError):
        gate.refuse_before_send()


def test_gates_when_writes_disabled_raises_refused() -> None:
    gate = host_or_disabled_write_gate(
        base_url="https://sandbox.example",
        writes_enabled=False,
        blocked_hosts=frozenset(),
    )
    with pytest.raises(WriteRefusedError):
        gate.refuse_before_send()