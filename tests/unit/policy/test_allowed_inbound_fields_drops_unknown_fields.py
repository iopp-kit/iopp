from __future__ import annotations

from iopp.policy.evaluation import allowed_inbound_fields
from iopp.policy.models import Phase
from iopp.policy.outcomes import Dropped

from ._helpers import build_sample_policy


def test_allowed_inbound_fields_with_unknown_field_returns_dropped() -> None:
    policy = build_sample_policy()

    result = allowed_inbound_fields(
        policy,
        "account",
        Phase.PARALLEL_RUN,
        {"unknown_field": "value"},
    )

    assert isinstance(result, Dropped)
    assert result.fields == ("unknown_field",)
    assert "unknown field" in result.reason
