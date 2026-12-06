from __future__ import annotations

import pytest
from pydantic import ValidationError

from iopp.lifecycle import ProviderManifest


def test_manifest_validation_with_duplicate_directions_raises_error() -> None:
    with pytest.raises(ValidationError, match="duplicate directions: \\['pull'\\]"):
        ProviderManifest(
            provider_name="example",
            lifecycle="migrating",
            directions=["pull", "pull"],
        )
