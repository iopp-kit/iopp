from __future__ import annotations

import asyncio
import threading
import time
from collections.abc import Callable, Mapping
from typing import Any

import certifi

from iopp._persistence import utcnow
from iopp.integration.governance.base.models.revision import merge_revision_metadata
from iopp.platform.observability.context import get_operation_context
from iopp.platform.observability.metrics import IntegrationMetrics
from iopp.platform.observability.tracing import outbound_request_span
from iopp.transport.auth import SingleFlightRefresh
from iopp.transport.circuit import CircuitState
from iopp.transport.errors import (
    IntegrationError,
    IntegrationErrorKind,
)
from iopp.transport.hooks import classify_response_with_hooks
from iopp.transport.httpx_shim import (
    URL,
    AsyncClient,
    Auth,
    Client,
    ConnectTimeout,
    Headers,
    Limits,
    PoolTimeout,
    ReadTimeout,
    RequestError,
    Response,
    Timeout,
    WriteTimeout,
)
from iopp.transport.rate_limit import (
    RateLimitBucket,
    local_rate_limited_error,
    provider_rate_limited_error,
)
from iopp.transport.retry import (
    RetryPolicy,
    run_with_retry_async,
    run_with_retry_sync,
)
from iopp.transport.settings import (
    BaseIntegrationSettings,
    TransportSettings,
    TrustStore,
)

try:
    import structlog
except Exception:  # pragma: no cover - optional fallback for partial environments
    structlog = None


_REDACTED_HEADERS = {"authorization", "proxy-authorization", "x-api-key"}


def build_timeout(settings: TransportSettings) -> Timeout:
    return Timeout(
        connect=settings.connect_timeout_s,
        read=settings.read_timeout_s,
        write=settings.write_timeout_s,
        pool=settings.pool_timeout_s,
    )


def build_limits(settings: TransportSettings) -> Limits:
    return Limits(max_connections=settings.max_connections)


def redact_headers(headers: Mapping[str, str]) -> dict[str, str]:
    redacted: dict[str, str] = {}
    for key, value in headers.items():
        if key.lower() in _REDACTED_HEADERS:
            redacted[key] = "***"
        else:
            redacted[key] = value
    return redacted


def build_structlog_processors() -> list[Callable[..., Any]]:
    if structlog is None:
        return []

    def processor(
        _logger: Any,
        _method_name: str,
        event_dict: dict[str, Any],
    ) -> dict[str, Any]:
        headers = event_dict.get("headers")
        if isinstance(headers, Mapping):
            event_dict["headers"] = redact_headers(
                {str(key): str(value) for key, value in headers.items()}
            )
        return event_dict

    return [processor]


def _build_verify_value(trust_store: TrustStore) -> bool | str:
    if trust_store is TrustStore.CERTIFI:
        return certifi.where()
    return True


def _get_retry_policy(settings: BaseIntegrationSettings) -> RetryPolicy:
    retry_policy = getattr(settings, "retry_policy", None)
    if isinstance(retry_policy, RetryPolicy):
        return retry_policy
    return RetryPolicy()


def _get_rate_limit_bucket(settings: BaseIntegrationSettings) -> RateLimitBucket | None:
    bucket = getattr(settings, "rate_limit_bucket", None)
    if isinstance(bucket, RateLimitBucket):
        return bucket
    return None


def _get_transport_override(settings: BaseIntegrationSettings) -> Any | None:
    return getattr(settings, "transport_override", None)


def _get_integration_metrics(settings: BaseIntegrationSettings) -> IntegrationMetrics | None:
    metrics = getattr(settings, "integration_metrics", None)
    if isinstance(metrics, IntegrationMetrics):
        return metrics
    return None


def _observability_labels(settings: BaseIntegrationSettings) -> tuple[str, str]:
    ctx = get_operation_context()
    if ctx is not None:
        return ctx.provider, ctx.direction
    return getattr(settings, "provider", "unknown"), settings.lane


def _client_default_metadata(
    settings: BaseIntegrationSettings,
) -> tuple[dict[str, str], dict[str, str]]:
    headers = {"User-Agent": settings.transport.user_agent}
    extra = getattr(settings, "extra_headers", None)
    if isinstance(extra, dict):
        headers.update({str(k): str(v) for k, v in extra.items()})
    return merge_revision_metadata(settings, headers=headers)


def _get_write_gate(settings: BaseIntegrationSettings) -> Any | None:
    return getattr(settings, "write_gate", None)


def _get_route_interval_limiter(settings: BaseIntegrationSettings) -> Any | None:
    return getattr(settings, "route_interval_limiter", None)


def _get_response_classifier(settings: BaseIntegrationSettings) -> Any | None:
    return getattr(settings, "response_classifier", None)


def _api_base_url(settings: BaseIntegrationSettings) -> str:
    raw = getattr(settings, "api_base_url", "") or ""
    return str(raw).rstrip("/")


def _map_request_error(error: Exception) -> IntegrationError:
    if isinstance(error, (ConnectTimeout, ReadTimeout, WriteTimeout, PoolTimeout)):
        return IntegrationError(
            kind=IntegrationErrorKind.TRANSIENT,
            message=str(error) or error.__class__.__name__,
        )
    if isinstance(error, RequestError):
        return IntegrationError(
            kind=IntegrationErrorKind.TRANSIENT,
            message=str(error) or error.__class__.__name__,
        )
    raise error


def _preview_url(url: URL | str) -> URL:
    if isinstance(url, URL):
        return url
    return URL(str(url))


class _BaseTransportRuntime:
    def __init__(self, settings: BaseIntegrationSettings) -> None:
        self._settings = settings
        self._retry_policy = _get_retry_policy(settings)
        self._rate_limit_bucket = _get_rate_limit_bucket(settings)
        self._circuits: dict[str, CircuitState] = {}
        self._lane = settings.lane
        self._refresh = SingleFlightRefresh()
        self._logger = structlog.get_logger(__name__) if structlog is not None else None
        self._processors = build_structlog_processors()
        self._configure_otel()

    def _configure_otel(self) -> None:
        if not self._settings.otel_enabled:
            return
        try:
            from opentelemetry.instrumentation.httpx import HTTPXClientInstrumentor
        except Exception:
            return
        HTTPXClientInstrumentor().instrument_client(self)  # type: ignore[arg-type]

    def _get_circuit(self, url: URL) -> CircuitState:
        host = url.host or "unknown"
        if host not in self._circuits:
            self._circuits[host] = CircuitState()
        return self._circuits[host]

    def _log(self, *, url: URL, headers: Headers, status_code: int | None = None) -> None:
        if self._logger is None or not self._settings.observability_enabled:
            return
        event_dict: dict[str, Any] = {
            "lane": self._lane,
            "host": url.host,
            "headers": dict(headers.items()),
        }
        if status_code is not None:
            event_dict["status_code"] = status_code
        for processor in self._processors:
            event_dict = processor(self._logger, "info", event_dict)
        self._logger.info("iopp.transport.request", **event_dict)


class TransportClient(_BaseTransportRuntime, Client):
    def __init__(
        self,
        *,
        settings: BaseIntegrationSettings,
        auth: Auth | None = None,
    ) -> None:
        headers, params = _client_default_metadata(settings)
        base_url = _api_base_url(settings)
        Client.__init__(
            self,
            base_url=base_url,
            timeout=build_timeout(settings.transport),
            limits=build_limits(settings.transport),
            auth=auth,
            headers=headers,
            params=params,
            transport=_get_transport_override(settings),
            verify=_build_verify_value(settings.transport.trust_store),
        )
        _BaseTransportRuntime.__init__(self, settings)
        self._lane_semaphore = threading.BoundedSemaphore(settings.transport.max_connections)

    def request(self, method: str, url: URL | str, **kwargs: Any) -> Response:
        is_write = bool(kwargs.pop("integration_is_write", False))
        route_template = kwargs.pop("integration_route_template", None)
        write_gate = _get_write_gate(self._settings)
        if is_write and write_gate is not None:
            write_gate.refuse_before_send()
        limiter = _get_route_interval_limiter(self._settings)
        if limiter is not None and route_template:
            limiter.wait_or_raise(route_template)

        preview_url = _preview_url(url)
        circuit = self._get_circuit(preview_url)
        refreshed = False
        response_classifier = _get_response_classifier(self._settings)

        def send_once() -> Response:
            nonlocal refreshed
            now = utcnow()
            circuit.before_request(now)
            if self._rate_limit_bucket is not None and not self._rate_limit_bucket.allow(now):
                raise local_rate_limited_error()
            provider, direction = _observability_labels(self._settings)
            started = time.perf_counter()
            try:
                with outbound_request_span(
                    provider=provider,
                    operation=method,
                    enabled=self._settings.otel_enabled,
                ):
                    response = super(TransportClient, self).request(method, url, **kwargs)
            except Exception as error:
                mapped_error = _map_request_error(error)
                circuit.record_failure(utcnow())
                raise mapped_error

            integration_error = classify_response_with_hooks(
                response,
                classifier=response_classifier,
            )
            if integration_error is not None:
                if integration_error.kind is IntegrationErrorKind.RATE_LIMITED:
                    integration_error = provider_rate_limited_error(integration_error.retry_after_s)
                    integration_error.http_status = response.status_code
                if (
                    integration_error.kind is IntegrationErrorKind.AUTHENTICATION
                    and not refreshed
                    and hasattr(self.auth, "refresh_token")
                ):
                    self._refresh.refresh(self.auth)  # type: ignore[arg-type]
                    refreshed = True
                    return send_once()
                circuit.record_failure(utcnow())
                raise integration_error

            circuit.record_success()
            if self._rate_limit_bucket is not None:
                self._rate_limit_bucket.sync_from_headers(response.headers, utcnow())
            metrics = _get_integration_metrics(self._settings)
            if metrics is not None and self._settings.observability_enabled:
                metrics.record_request(
                    provider=provider,
                    direction=direction,
                    status_code=response.status_code,
                    duration_s=time.perf_counter() - started,
                )
            self._log(
                url=preview_url,
                headers=response.headers,
                status_code=response.status_code,
            )
            return response

        acquired = self._lane_semaphore.acquire(timeout=self._settings.transport.pool_timeout_s)
        if not acquired:
            raise IntegrationError(
                kind=IntegrationErrorKind.TRANSIENT,
                message=f"Lane {self._lane} is saturated",
            )
        try:
            return run_with_retry_sync(send_once, policy=self._retry_policy)
        finally:
            self._lane_semaphore.release()


class TransportAsyncClient(_BaseTransportRuntime, AsyncClient):
    def __init__(
        self,
        *,
        settings: BaseIntegrationSettings,
        auth: Auth | None = None,
    ) -> None:
        headers, params = _client_default_metadata(settings)
        base_url = _api_base_url(settings)
        AsyncClient.__init__(
            self,
            base_url=base_url,
            timeout=build_timeout(settings.transport),
            limits=build_limits(settings.transport),
            auth=auth,
            headers=headers,
            params=params,
            transport=_get_transport_override(settings),
            verify=_build_verify_value(settings.transport.trust_store),
        )
        _BaseTransportRuntime.__init__(self, settings)
        self._lane_semaphore = asyncio.BoundedSemaphore(settings.transport.max_connections)

    async def request(self, method: str, url: URL | str, **kwargs: Any) -> Response:
        is_write = bool(kwargs.pop("integration_is_write", False))
        route_template = kwargs.pop("integration_route_template", None)
        write_gate = _get_write_gate(self._settings)
        if is_write and write_gate is not None:
            write_gate.refuse_before_send()
        limiter = _get_route_interval_limiter(self._settings)
        if limiter is not None and route_template:
            limiter.wait_or_raise(route_template)

        preview_url = _preview_url(url)
        circuit = self._get_circuit(preview_url)
        refreshed = False
        response_classifier = _get_response_classifier(self._settings)

        async def send_once() -> Response:
            nonlocal refreshed
            now = utcnow()
            circuit.before_request(now)
            if self._rate_limit_bucket is not None and not self._rate_limit_bucket.allow(now):
                raise local_rate_limited_error()
            provider, direction = _observability_labels(self._settings)
            started = time.perf_counter()
            try:
                with outbound_request_span(
                    provider=provider,
                    operation=method,
                    enabled=self._settings.otel_enabled,
                ):
                    response = await super(TransportAsyncClient, self).request(
                        method, url, **kwargs
                    )
            except Exception as error:
                mapped_error = _map_request_error(error)
                circuit.record_failure(utcnow())
                raise mapped_error

            integration_error = classify_response_with_hooks(
                response,
                classifier=response_classifier,
            )
            if integration_error is not None:
                if integration_error.kind is IntegrationErrorKind.RATE_LIMITED:
                    integration_error = provider_rate_limited_error(integration_error.retry_after_s)
                    integration_error.http_status = response.status_code
                if (
                    integration_error.kind is IntegrationErrorKind.AUTHENTICATION
                    and not refreshed
                    and hasattr(self.auth, "async_refresh_token")
                ):
                    await self._refresh.refresh_async(self.auth)  # type: ignore[arg-type]
                    refreshed = True
                    return await send_once()
                circuit.record_failure(utcnow())
                raise integration_error

            circuit.record_success()
            if self._rate_limit_bucket is not None:
                self._rate_limit_bucket.sync_from_headers(response.headers, utcnow())
            metrics = _get_integration_metrics(self._settings)
            if metrics is not None and self._settings.observability_enabled:
                metrics.record_request(
                    provider=provider,
                    direction=direction,
                    status_code=response.status_code,
                    duration_s=time.perf_counter() - started,
                )
            self._log(
                url=preview_url,
                headers=response.headers,
                status_code=response.status_code,
            )
            return response

        try:
            await asyncio.wait_for(
                self._lane_semaphore.acquire(),
                timeout=self._settings.transport.pool_timeout_s,
            )
        except TimeoutError as error:
            raise IntegrationError(
                kind=IntegrationErrorKind.TRANSIENT,
                message=f"Lane {self._lane} is saturated",
            ) from error
        try:
            return await run_with_retry_async(send_once, policy=self._retry_policy)
        finally:
            self._lane_semaphore.release()


def build_sync_client(settings: BaseIntegrationSettings, auth: Auth | None = None) -> Client:
    return TransportClient(settings=settings, auth=auth)


def build_async_client(
    settings: BaseIntegrationSettings,
    auth: Auth | None = None,
) -> AsyncClient:
    return TransportAsyncClient(settings=settings, auth=auth)
