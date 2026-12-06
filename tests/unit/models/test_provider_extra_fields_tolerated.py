from __future__ import annotations

from iopp.models import ProviderModel


class SampleProviderDto(ProviderModel):
    id: str
    name: str | None = None


def test_provider_extra_fields_tolerated_with_undeclared_properties_parse_without_error() -> None:
    dto = SampleProviderDto.model_validate(
        {"id": "1", "name": "Acme", "vendor_only_flag": True, "nested": {"x": 1}}
    )

    assert dto.id == "1"
    assert dto.model_extra == {"vendor_only_flag": True, "nested": {"x": 1}}