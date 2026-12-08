from __future__ import annotations

import asyncio
import threading
from collections.abc import Generator
from dataclasses import dataclass, field
from typing import Any, Protocol

from iopp.transport.httpx_shim import Auth, Request


@dataclass(frozen=True, slots=True)
class BearerTokenAuth(Auth):
    """Static bearer token for provider APIs."""

    token: str

    def auth_flow(self, request: Request) -> Generator[Request, Any, None]:
        request.headers["Authorization"] = f"Bearer {self.token.strip()}"
        yield request


class RefreshableAuth(Protocol):
    def refresh_token(self) -> None: ...


class AsyncRefreshableAuth(Protocol):
    async def async_refresh_token(self) -> None: ...


@dataclass(slots=True)
class SingleFlightRefresh:
    """Coordinate one token refresh per credential at a time."""

    _async_lock: asyncio.Lock = field(default_factory=asyncio.Lock)
    _sync_condition: threading.Condition = field(default_factory=threading.Condition)
    _sync_refresh_in_progress: bool = False

    def refresh(self, auth: RefreshableAuth) -> None:
        with self._sync_condition:
            if self._sync_refresh_in_progress:
                while self._sync_refresh_in_progress:
                    self._sync_condition.wait()
                return
            self._sync_refresh_in_progress = True
        try:
            auth.refresh_token()
        finally:
            with self._sync_condition:
                self._sync_refresh_in_progress = False
                self._sync_condition.notify_all()

    async def refresh_async(self, auth: AsyncRefreshableAuth) -> None:
        async with self._async_lock:
            await auth.async_refresh_token()
