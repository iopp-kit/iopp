from __future__ import annotations

import pytest

from iopp.transport.errors import IntegrationErrorKind, WriteRefusedError, refused_before_send_error
from iopp.transport.hooks import BodySubstringRateLimitClassifier, classify_response_with_hooks
from iopp.transport.httpx_shim import Response
from iopp.transport.route_interval import RouteIntervalLimiter


def test_hooks_with_refused_before_send_reports_kind() -> None:
    err = refused_before_send_error()
    assert err.kind is IntegrationErrorKind.REFUSED_BEFORE_SEND
    assert not err.retryable


def test_hooks_with_body_substring_classifier_reports_rate_limited() -> None:
    classifier = BodySubstringRateLimitClassifier(fragments=("Zu viele",))
    response = Response(400, text="Zu viele Anfragen")
    err = classify_response_with_hooks(response, classifier=classifier)
    assert err is not None
    assert err.kind is IntegrationErrorKind.RATE_LIMITED


def test_hooks_with_route_interval_limiter_reports_success() -> None:
    limiter = RouteIntervalLimiter(per_second=100.0, min_intervals={"/x": 0.01})
    assert limiter.wait("/x")
    assert limiter.wait("/x")


def test_hooks_with_write_refused_raises_subclass() -> None:
    with pytest.raises(WriteRefusedError):
        raise refused_before_send_error("blocked")