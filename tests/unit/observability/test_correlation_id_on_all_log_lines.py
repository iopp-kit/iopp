from __future__ import annotations

import io

import structlog
from iopp.observability.context import operation_scope
from iopp.observability.logging import configure_integration_logging


def test_correlation_id_on_all_log_lines_with_bound_scope_includes_field() -> None:
    configure_integration_logging()
    buffer = io.StringIO()
    structlog.configure(
        processors=[
            structlog.processors.JSONRenderer(),
        ],
        logger_factory=structlog.PrintLoggerFactory(file=buffer),
    )
    log = structlog.get_logger("test")

    with operation_scope(
        provider="acme",
        direction="pull",
        operation="pull.contacts",
        correlation_id="corr-123",
    ):
        from iopp.observability.logging import _merge_operation_context

        event = _merge_operation_context(log, "info", {"event": "run"})
        assert event["correlation_id"] == "corr-123"