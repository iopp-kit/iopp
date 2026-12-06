from __future__ import annotations

from iopp.transport.rate_limit import (
    RateLimitBucket,
    local_rate_limited_error,
    provider_rate_limited_error,
)

from iopp._persistence import utcnow
from iopp.transport import IntegrationErrorKind


def test_rate_limit_with_local_bucket_throttles_when_empty() -> None:
    bucket = RateLimitBucket(capacity=1, refill_rate=0.1)
    assert bucket.allow(utcnow()) is True
    assert bucket.allow(utcnow()) is False

    error = local_rate_limited_error()
    assert error.kind is IntegrationErrorKind.RATE_LIMITED


def test_rate_limit_with_provider_outcome_marks_rate_limited_kind() -> None:
    error = provider_rate_limited_error(retry_after_s=2.0)
    assert error.kind is IntegrationErrorKind.RATE_LIMITED
    assert error.retry_after_s == 2.0
