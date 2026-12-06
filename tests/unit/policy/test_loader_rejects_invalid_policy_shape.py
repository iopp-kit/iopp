from __future__ import annotations

import pytest
from iopp.policy.loader import load_policy


def test_loader_rejects_invalid_policy_shape_with_bad_owner_raises_value_error(tmp_path) -> None:
    policy_path = tmp_path / "ownership.yaml"
    policy_path.write_text(
        """
default:
  ops: [read]
models:
  account:
    ops: [read, create, update]
    delete_mode: archive
    fields:
      name:
        owner: maybe
        direction: both
""".strip(),
        encoding="utf-8",
    )

    with pytest.raises(ValueError, match="Invalid ownership policy"):
        load_policy(policy_path)
