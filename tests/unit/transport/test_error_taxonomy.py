from __future__ import annotations

from iopp.transport.httpx_shim import Response

from iopp.transport import IntegrationErrorKind, classify_response


def test_error_taxonomy_with_mappings_reports_result() -> None:
    cases = {
        401: IntegrationErrorKind.AUTHENTICATION,
        404: IntegrationErrorKind.NOT_FOUND,
        422: IntegrationErrorKind.VALIDATION,
        429: IntegrationErrorKind.RATE_LIMITED,
        503: IntegrationErrorKind.TRANSIENT,
    }

    for status_code, kind in cases.items():
        response = Response(status_code, json={"message": f"status={status_code}"})
        error = classify_response(response)
        assert error is not None
        assert error.kind is kind
