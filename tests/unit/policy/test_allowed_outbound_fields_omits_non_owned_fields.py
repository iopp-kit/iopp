from __future__ import annotations

from iopp.policy.evaluation import allowed_outbound_fields
from iopp.policy.models import Operation, Phase
from iopp.policy.outcomes import Allowed

from ._helpers import build_sample_policy


def test_allowed_outbound_fields_with_non_owned_fields_omits_non_owned_fields() -> None:
    policy = build_sample_policy()

    result = allowed_outbound_fields(
        policy,
        "account",
        Phase.POST_CUTOVER,
        {
            "name": "Acme",
            "notes": "ship now",
            "remote_id": "vendor-1",
        },
        Operation.UPDATE,
    )

    assert isinstance(result, Allowed)
    assert result.fields == {"name": "Acme", "notes": "ship now"}
