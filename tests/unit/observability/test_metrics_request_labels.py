from __future__ import annotations

from iopp.observability.metrics import (
    MetricsRegistry,
    register_standard_metrics,
)


def test_metrics_request_labels_with_success_status_records_success_outcome() -> None:
    metrics = register_standard_metrics(MetricsRegistry())
    metrics.record_request(provider="acme", direction="pull", status_code=200, duration_s=0.1)

    assert metrics.requests_total[("acme", "pull", "success")] == 1