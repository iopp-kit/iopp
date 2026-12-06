from __future__ import annotations

from iopp.policy.evaluation import allowed_inbound_fields
from iopp.policy.models import ConflictMode, Phase
from iopp.policy.outcomes import Conflict
from iopp.policy.sync_state import content_hash

from ._helpers import SyncStateStub, build_sample_policy


def test_both_owned_field_with_changed_hash_returns_manual_review_conflict() -> None:
    policy = build_sample_policy()
    sync_state = SyncStateStub(last_pushed_hash=content_hash({"shared": "old"}))

    result = allowed_inbound_fields(
        policy,
        "ticketed",
        Phase.PARALLEL_RUN,
        {"shared": "new"},
        sync_state=sync_state,
    )

    assert isinstance(result, Conflict)
    assert result.conflict_mode is ConflictMode.MANUAL_REVIEW
    assert result.fields == ("shared",)
