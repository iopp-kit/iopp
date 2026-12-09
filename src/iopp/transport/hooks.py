"""Optional provider hooks composed around shared transport behavior."""

from __future__ import annotations

from typing import Protocol

from iopp.transport.errors import IntegrationError, IntegrationErrorKind, classify_response
from iopp.transport.httpx_shim import Response


class WriteGate(Protocol):
    def refuse_before_send(self) -> None:
        """Raise IntegrationError when the outbound write must not be sent."""


class ResponseClassifier(Protocol):
    def after_classify(
        self,
        response: Response,
        error: IntegrationError | None,
    ) -> IntegrationError | None:
        """Refine or replace the error from ``classify_response`` (success passes error=None)."""


def classify_response_with_hooks(
    response: Response,
    *,
    classifier: ResponseClassifier | None = None,
) -> IntegrationError | None:
    base = classify_response(response) if response.status_code >= 400 else None
    if classifier is None:
        return base
    return classifier.after_classify(response, base)


class BodySubstringRateLimitClassifier:
    """Treat selected 4xx bodies as rate limiting (provider-specific heuristic)."""

    def __init__(self, *, fragments: tuple[str, ...], status_codes: frozenset[int] = frozenset({400})) -> None:
        self._fragments = fragments
        self._status_codes = status_codes

    def after_classify(
        self,
        response: Response,
        error: IntegrationError | None,
    ) -> IntegrationError | None:
        if response.status_code not in self._status_codes:
            return error
        body = (getattr(response, "text", None) or "")[:500]
        if not any(fragment in body for fragment in self._fragments):
            return error
        return IntegrationError(
            kind=IntegrationErrorKind.RATE_LIMITED,
            message=body or "rate limited",
            http_status=response.status_code,
            retryable_override=True,
        )