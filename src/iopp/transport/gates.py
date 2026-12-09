"""Block outbound writes before HTTP send (constitution-style gates)."""

from __future__ import annotations

from collections.abc import Callable
from typing import Protocol
from urllib.parse import urlparse

from iopp.transport.errors import WriteRefusedError


class CallableWriteGate:
    def __init__(self, check: Callable[[], None]) -> None:
        self._check = check

    def refuse_before_send(self) -> None:
        self._check()


class HostDisabledWriteGate(Protocol):
    def refuse_before_send(self) -> None: ...


def host_or_disabled_write_gate(
    *,
    base_url: str,
    writes_enabled: bool,
    blocked_hosts: frozenset[str],
) -> CallableWriteGate:
    def _check() -> None:
        host = (urlparse(base_url or "").hostname or "").lower()
        if host in blocked_hosts or not writes_enabled:
            raise WriteRefusedError("refused_before_send")

    return CallableWriteGate(_check)