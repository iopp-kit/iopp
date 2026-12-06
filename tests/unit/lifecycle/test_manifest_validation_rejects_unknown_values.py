from __future__ import annotations

import pytest
from pydantic import ValidationError

from iopp.lifecycle import ProviderManifest


def test_manifest_validation_with_unknown_lifecycle_raises_error() -> None:
    with pytest.raises(ValidationError, match="unknown lifecycle 'legacy'"):
        ProviderManifest(
            provider_name="example",
            lifecycle="legacy",
            directions=["pull"],
        )


def test_manifest_validation_with_unknown_direction_raises_error() -> None:
    with pytest.raises(ValidationError, match="unknown direction 'export'"):
        ProviderManifest(
            provider_name="example",
            lifecycle="migrating",
            directions=["pull", "export"],
        )
