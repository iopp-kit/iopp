from __future__ import annotations

import json
from pathlib import Path

from iopp.testing.contract_check import validate_fixtures_against_dto
from pydantic import Field

from iopp.models import ProviderModel


class StrictDto(ProviderModel):
    id: str
    count: int = Field(ge=0)


def test_contract_check_with_invalid_fixture_fails_validation(tmp_path: Path) -> None:
    fixture_dir = tmp_path / "fx"
    fixture_dir.mkdir()
    (fixture_dir / "bad.json").write_text(
        json.dumps({"response": {"json": {"id": "1", "count": -1}}}),
        encoding="utf-8",
    )

    results = validate_fixtures_against_dto(StrictDto, fixture_dir)

    assert len(results) == 1
    assert results[0].ok is False
    assert results[0].error is not None