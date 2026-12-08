from __future__ import annotations

from dataclasses import dataclass
from enum import StrEnum
from typing import Any

from iopp.transport.httpx_shim import Headers, Response


class IntegrationErrorKind(StrEnum):
    TRANSIENT = "transient"
    RATE_LIMITED = "rate_limited"
    AUTHENTICATION = "authentication"
    VALIDATION = "validation"
    NOT_FOUND = "not_found"
    PERMANENT = "permanent"
    REFUSED_BEFORE_SEND = "refused_before_send"


def _extract_provider_request_id(headers: Headers) -> str | None:
    for key in ("x-request-id", "request-id", "x-correlation-id"):
        value = headers.get(key)
        if value:
            return value
    return None


def _extract_message(payload: Any) -> str | None:
    if isinstance(payload, dict):
        for key in ("message", "error", "detail"):
            value = payload.get(key)
            if isinstance(value, str) and value.strip():
                return value.strip()
    if isinstance(payload, list) and payload and isinstance(payload[0], str):
        return payload[0]
    return None


@dataclass(slots=True)
class IntegrationError(Exception):
    kind: IntegrationErrorKind
    message: str
    http_status: int | None = None
    provider_request_id: str | None = None
    retry_after_s: float | None = None
    retryable_override: bool | None = None

    @property
    def retryable(self) -> bool:
        if self.retryable_override is not None:
            return self.retryable_override
        return self.kind in {
            IntegrationErrorKind.TRANSIENT,
            IntegrationErrorKind.RATE_LIMITED,
        }

    def __str__(self) -> str:
        return self.message


class WriteRefusedError(IntegrationError):
    """Outbound write blocked before HTTP send (host policy / constitution)."""

    def __init__(self, message: str = "refused_before_send") -> None:
        super().__init__(
            kind=IntegrationErrorKind.REFUSED_BEFORE_SEND,
            message=message,
            retryable_override=False,
        )


def refused_before_send_error(message: str = "refused_before_send") -> WriteRefusedError:
    return WriteRefusedError(message)


def classify_response(response: Response) -> IntegrationError | None:
    """Map a provider response to the shared error taxonomy."""

    status_code = response.status_code
    if status_code < 400:
        return None

    message = f"Provider returned HTTP {status_code}"
    try:
        payload = response.json()
    except Exception:
        payload = None
    parsed_message = _extract_message(payload)
    if parsed_message:
        message = parsed_message

    provider_request_id = _extract_provider_request_id(response.headers)
    retry_after_header = response.headers.get("retry-after")
    retryable_override: bool | None = None
    retry_after_s: float | None = None

    if status_code in {408, 425} or 500 <= status_code <= 599:
        kind = IntegrationErrorKind.TRANSIENT
    elif status_code == 429:
        kind = IntegrationErrorKind.RATE_LIMITED
        retryable_override = retry_after_header != "0"
        if retry_after_header is not None:
            try:
                retry_after_s = float(retry_after_header)
            except ValueError:
                retry_after_s = None
    elif status_code in {401, 403}:
        kind = IntegrationErrorKind.AUTHENTICATION
        retryable_override = False
    elif status_code == 404:
        kind = IntegrationErrorKind.NOT_FOUND
        retryable_override = False
    elif status_code in {400, 409, 422}:
        kind = IntegrationErrorKind.VALIDATION
        retryable_override = False
    else:
        kind = IntegrationErrorKind.PERMANENT
        retryable_override = False

    return IntegrationError(
        kind=kind,
        message=message,
        http_status=status_code,
        provider_request_id=provider_request_id,
        retry_after_s=retry_after_s,
        retryable_override=retryable_override,
    )
