from __future__ import annotations

import pytest
from pydantic import ValidationError

from iopp.lifecycle import LifecycleSwitchSnapshot


def test_switch_snapshot_with_unknown_key_raises_error() -> None:
    with pytest.raises(ValidationError, match="pull_enabled"):
        LifecycleSwitchSnapshot(pull_enabled=False)
