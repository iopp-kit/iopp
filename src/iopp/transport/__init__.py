"""Shared HTTP transport primitives for provider integrations."""

from __future__ import annotations

import importlib

from iopp.transport.auth import (
    AsyncRefreshableAuth,
    RefreshableAuth,
    SingleFlightRefresh,
)
from iopp.transport.circuit import CircuitPhase, CircuitState
from iopp.transport.errors import (
    IntegrationError,
    IntegrationErrorKind,
    classify_response,
)
from iopp.transport.httpx_shim import (
    AsyncClient,
    Client,
    Headers,
    MockTransport,
    Request,
    Response,
    get_mock_transport,
)
from iopp.transport.pagination import (
    CursorPaginator,
    LinkHeaderPaginator,
    OffsetPaginator,
    PageTokenPaginator,
    PaginatedListConfig,
    PaginationStrategy,
)
from iopp.transport.rate_limit import (
    RateLimitBucket,
    local_rate_limited_error,
    provider_rate_limited_error,
)
from iopp.transport.retry import RetryPolicy
from iopp.transport.settings import (
    BaseIntegrationSettings,
    TransportSettings,
    TrustStore,
)

__all__ = [
    "AsyncClient",
    "AsyncRefreshableAuth",
    "BaseIntegrationSettings",
    "CircuitPhase",
    "CircuitState",
    "Client",
    "CursorPaginator",
    "Headers",
    "IntegrationError",
    "IntegrationErrorKind",
    "LinkHeaderPaginator",
    "MockTransport",
    "OffsetPaginator",
    "PaginatedListConfig",
    "PageTokenPaginator",
    "PaginationStrategy",
    "RateLimitBucket",
    "RefreshableAuth",
    "Request",
    "Response",
    "RetryPolicy",
    "SingleFlightRefresh",
    "TransportSettings",
    "TrustStore",
    "build_async_client",
    "build_limits",
    "build_structlog_processors",
    "build_sync_client",
    "build_timeout",
    "classify_response",
    "get_mock_transport",
    "local_rate_limited_error",
    "provider_rate_limited_error",
    "redact_headers",
]

_CLIENT_EXPORTS = frozenset(
    {
        "build_async_client",
        "build_limits",
        "build_structlog_processors",
        "build_sync_client",
        "build_timeout",
        "redact_headers",
    }
)


def __getattr__(name: str) -> object:
    if name in _CLIENT_EXPORTS:
        client = importlib.import_module("iopp.transport.client")
        return getattr(client, name)
    msg = f"module {__name__!r} has no attribute {name!r}"
    raise AttributeError(msg)
