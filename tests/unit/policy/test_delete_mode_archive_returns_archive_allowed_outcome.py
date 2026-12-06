from __future__ import annotations

from iopp.policy.evaluation import allowed_model_operation
from iopp.policy.models import Operation, Phase
from iopp.policy.outcomes import Allowed

from ._helpers import build_sample_policy


def test_delete_mode_archive_with_delete_operation_returns_archive_allowed_outcome() -> None:
    policy = build_sample_policy()

    result = allowed_model_operation(policy, "account", Phase.PARALLEL_RUN, Operation.DELETE)

    assert isinstance(result, Allowed)
    assert result.effective_operation is Operation.ARCHIVE
