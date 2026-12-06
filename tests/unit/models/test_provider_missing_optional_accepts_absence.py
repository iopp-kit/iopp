from __future__ import annotations

from iopp.models import ProviderModel


class SampleProviderDto(ProviderModel):
    id: str
    note: str | None = None


def test_provider_missing_optional_accepts_absence_with_field_omitted_parses_value() -> None:  # noqa: E501
    dto = SampleProviderDto.model_validate({"id": "42"})

    assert dto.note is None