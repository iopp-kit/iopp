from __future__ import annotations

from iopp.policy.evaluation import allowed_inbound_fields
from iopp.policy.models import Phase
from iopp.policy.outcomes import Dropped

from ._helpers import build_sample_policy


def test_allowed_inbound_fields_with_disallowed_blank_value_returns_dropped() -> None:
    policy = build_sample_policy()

    result = allowed_inbound_fields(
        policy,
        "account",
        Phase.PARALLEL_RUN,
        {"nickname": ""},
    )

    assert isinstance(result, Dropped)
    assert result.fields == ("nickname",)
    assert "blank" in result.reason
