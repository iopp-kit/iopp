from __future__ import annotations

import contextlib
from collections.abc import Iterator


@contextlib.contextmanager
def outbound_request_span(
    *,
    provider: str,
    operation: str,
    enabled: bool,
) -> Iterator[None]:
    """Optional OTEL span for outbound HTTP; no-op when disabled or OTEL missing."""
    if not enabled:
        yield
        return
    try:
        from opentelemetry import trace
    except ImportError:
        yield
        return
    tracer = trace.get_tracer("iopp.transport")
    with tracer.start_as_current_span(
        "iopp.outbound",
        attributes={"provider": provider, "operation": operation},
    ):
        yield


def current_trace_id() -> str | None:
    try:
        from opentelemetry import trace
    except ImportError:
        return None
    span = trace.get_current_span()
    context = span.get_span_context()
    if not context.is_valid:
        return None
    return format(context.trace_id, "032x")