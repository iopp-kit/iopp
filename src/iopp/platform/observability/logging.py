from __future__ import annotations

from typing import Any

from iopp.platform.observability.context import get_operation_context
from iopp.platform.observability.redaction import RedactionPolicy, redact_event_dict
from iopp.platform.observability.tracing import current_trace_id

_CONFIGURED = False
_POLICY = RedactionPolicy()


def configure_integration_logging(*, redaction: RedactionPolicy | None = None) -> None:
    global _CONFIGURED, _POLICY
    if redaction is not None:
        _POLICY = redaction
    if _CONFIGURED:
        return
    try:
        import structlog
    except ImportError:
        return
    processors = [
        _merge_operation_context,
        _merge_trace_id,
        _apply_redaction,
        structlog.processors.add_log_level,
        structlog.processors.TimeStamper(fmt="iso"),
    ]
    structlog.configure(processors=processors)
    _CONFIGURED = True


def _merge_operation_context(
    _logger: Any,
    _method_name: str,
    event_dict: dict[str, Any],
) -> dict[str, Any]:
    ctx = get_operation_context()
    if ctx is None:
        return event_dict
    merged = dict(event_dict)
    merged.update(
        {
            "provider": ctx.provider,
            "direction": ctx.direction,
            "operation": ctx.operation,
            "resource": ctx.resource,
            "correlation_id": ctx.correlation_id,
            "run_id": ctx.run_id,
        }
    )
    return merged


def _merge_trace_id(
    _logger: Any,
    _method_name: str,
    event_dict: dict[str, Any],
) -> dict[str, Any]:
    trace_id = current_trace_id()
    if trace_id is None:
        return event_dict
    merged = dict(event_dict)
    merged["trace_id"] = trace_id
    return merged


def _apply_redaction(
    _logger: Any,
    _method_name: str,
    event_dict: dict[str, Any],
) -> dict[str, Any]:
    return redact_event_dict(event_dict, _POLICY)


def assert_log_redaction(captured_lines: list[str], forbidden_substrings: list[str]) -> None:
    for line in captured_lines:
        lowered = line.lower()
        for needle in forbidden_substrings:
            if needle.lower() in lowered:
                raise AssertionError(f"forbidden substring {needle!r} found in log line")