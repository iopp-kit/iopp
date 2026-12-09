from __future__ import annotations

from iopp.platform.observability.exchange_log import ExchangeLogRecord, build_safe_summary


def test_exchange_log_when_allowed_keys_set_returns_safe_summary() -> None:
    allowed = frozenset({"http_status", "source_id"})
    raw = {"http_status": 200, "source_id": "GET /firmen/all", "token": "secret"}
    assert build_safe_summary(raw, allowed) == {"http_status": 200, "source_id": "GET /firmen/all"}


def test_exchange_log_when_record_created_returns_pull_direction() -> None:
    row = ExchangeLogRecord(
        integration_id="sample",
        direction="pull",
        operation_id="GET /items",
        outcome="succeeded",
        http_status=200,
    )
    assert row.direction == "pull"
    assert row.outcome == "succeeded"