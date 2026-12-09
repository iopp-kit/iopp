from __future__ import annotations

from iopp.transport.idempotency import make_idempotency_key


def test_idempotency_when_input_long_returns_bounded_key() -> None:
    raw = "x" * 300
    assert len(make_idempotency_key(raw, "op")) <= 255