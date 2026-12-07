from __future__ import annotations

import pytest
from iopp.lifecycle import LifecycleSwitchSnapshot
from pydantic import ValidationError


def test_switch_snapshot_with_unknown_key_raises_error() -> None:
    with pytest.raises(ValidationError, match="pull_enabled"):
        LifecycleSwitchSnapshot(pull_enabled=False)
