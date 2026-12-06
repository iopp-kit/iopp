from __future__ import annotations

import pytest
from pydantic import ValidationError

from iopp.models import ProviderModel, RequiredFieldMissing


class WireDto(ProviderModel):
    id: str


def _map_to_domain(dto: WireDto) -> str:
    if not dto.id.strip():
        raise RequiredFieldMissing("id is semantically required")
    return dto.id


def test_mapper_raises_mapping_error_not_validation_error_with_semantic_gap_raises_error() -> None:  # noqa: E501
    dto = WireDto.model_validate({"id": "   "})

    with pytest.raises(RequiredFieldMissing):
        _map_to_domain(dto)


def test_mapper_raises_mapping_error_not_validation_error_with_invalid_parse_raises_error() -> None:  # noqa: E501
    with pytest.raises(ValidationError):
        WireDto.model_validate({"id": 123})