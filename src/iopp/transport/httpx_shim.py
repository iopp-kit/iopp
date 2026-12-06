"""Single import site for httpx2 (enforced by import-linter on consumers)."""

from __future__ import annotations

from typing import TYPE_CHECKING

import httpx2

if TYPE_CHECKING:
    from collections.abc import Callable

Client = httpx2.Client
AsyncClient = httpx2.AsyncClient
Request = httpx2.Request
Response = httpx2.Response
Headers = httpx2.Headers
Auth = httpx2.Auth
URL = httpx2.URL
Timeout = httpx2.Timeout
Limits = httpx2.Limits
MockTransport = httpx2.MockTransport
RequestError = httpx2.RequestError
HTTPError = httpx2.HTTPError
ConnectTimeout = httpx2.ConnectTimeout
ReadTimeout = httpx2.ReadTimeout
WriteTimeout = httpx2.WriteTimeout
PoolTimeout = httpx2.PoolTimeout


def get_mock_transport(handler: Callable[..., Response]) -> MockTransport:
    """Build a MockTransport for fixture replay tests."""

    return httpx2.MockTransport(handler)
