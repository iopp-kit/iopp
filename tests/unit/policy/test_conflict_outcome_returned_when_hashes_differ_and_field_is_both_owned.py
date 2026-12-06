from __future__ import annotations

from iopp.policy.evaluation import allowed_outbound_fields
from iopp.policy.models import ConflictMode, Operation, Phase
from iopp.policy.outcomes import Conflict
from iopp.policy.sync_state import content_hash

from ._helpers import SyncStateStub, build_sample_policy


def test_conflict_outcome_with_both_owned_field_and_hash_difference_returns_conflict() -> None:
    policy = build_sample_policy()
    sync_state = SyncStateStub(last_pulled_hash=content_hash({"shared": "old"}))

    result = allowed_outbound_fields(
        policy,
        "account",
        Phase.PARALLEL_RUN,
        {"shared": "new"},
        Operation.UPDATE,
        sync_state=sync_state,
        change_actor="user:1",
        provider="sample",
    )

    assert isinstance(result, Conflict)
    assert result.fields == ("shared",)
    assert result.conflict_mode is ConflictMode.MANUAL_REVIEW
