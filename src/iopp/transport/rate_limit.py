from __future__ import annotations

from dataclasses import dataclass
from datetime import datetime

from iopp.transport.errors import IntegrationError, IntegrationErrorKind
from iopp.transport.httpx_shim import Headers


@dataclass(slots=True)
class RateLimitBucket:
    """Per-credential local token bucket."""

    capacity: int
    refill_rate: float
    tokens: float | None = None
    updated_at: datetime | None = None

    def __post_init__(self) -> None:
        if self.capacity <= 0:
            raise ValueError("capacity must be positive")
        if self.refill_rate <= 0:
            raise ValueError("refill_rate must be positive")
        if self.tokens is None:
            self.tokens = float(self.capacity)

    def _refill(self, now: datetime) -> None:
        if self.updated_at is None:
            self.updated_at = now
            return
        elapsed_s = (now - self.updated_at).total_seconds()
        self.tokens = min(float(self.capacity), float(self.tokens) + elapsed_s * self.refill_rate)
        self.updated_at = now

    def allow(self, now: datetime) -> bool:
        self._refill(now)
        assert self.tokens is not None
        if self.tokens < 1:
            return False
        self.tokens -= 1
        return True

    def sync_from_headers(self, headers: Headers, now: datetime) -> None:
        remaining = headers.get("x-ratelimit-remaining")
        if remaining is None:
            return
        try:
            self.tokens = max(0.0, float(remaining))
        except ValueError:
            return
        self.updated_at = now


def local_rate_limited_error(retry_after_s: float | None = None) -> IntegrationError:
    return IntegrationError(
        kind=IntegrationErrorKind.RATE_LIMITED,
        message="Local rate limit bucket is empty",
        retry_after_s=retry_after_s,
    )


def provider_rate_limited_error(retry_after_s: float | None = None) -> IntegrationError:
    return IntegrationError(
        kind=IntegrationErrorKind.RATE_LIMITED,
        message="Provider rate limited the request",
        retry_after_s=retry_after_s,
    )
