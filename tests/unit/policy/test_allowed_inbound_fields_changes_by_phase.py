from __future__ import annotations

from iopp.policy.evaluation import allowed_inbound_fields
from iopp.policy.models import Phase
from iopp.policy.outcomes import Allowed, Dropped

from ._helpers import build_sample_policy


def test_allowed_inbound_fields_with_phase_override_changes_by_phase_returns_expected_outcome(
) -> None:
    policy = build_sample_policy()

    parallel_result = allowed_inbound_fields(
        policy,
        "account",
        Phase.PARALLEL_RUN,
        {"status": "active"},
    )
    cutover_result = allowed_inbound_fields(
        policy,
        "account",
        Phase.POST_CUTOVER,
        {"status": "active"},
    )

    assert isinstance(parallel_result, Allowed)
    assert parallel_result.fields == {"status": "active"}
    assert isinstance(cutover_result, Dropped)
    assert cutover_result.fields == ("status",)
