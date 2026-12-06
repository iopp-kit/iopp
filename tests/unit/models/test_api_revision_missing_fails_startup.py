from __future__ import annotations

import pytest
from iopp.models.revision import ApiRevisionFields


def test_api_revision_missing_fails_startup_with_required_flag_fails_validation() -> None:
    with pytest.raises(ValueError, match="api_revision"):
        ApiRevisionFields(api_revision="", api_revision_required=True)