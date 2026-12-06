from __future__ import annotations

import json
from dataclasses import dataclass
from pathlib import Path
from typing import Any

from pydantic import ValidationError

from iopp.integration.governance.base.models import ProviderModel


@dataclass(frozen=True, slots=True)
class ContractValidationResult:
    fixture_path: Path
    dto_type: str
    ok: bool
    error: str | None = None


def validate_fixtures_against_dto(
    dto_type: type[ProviderModel],
    fixture_dir: Path,
) -> list[ContractValidationResult]:
    results: list[ContractValidationResult] = []
    for path in sorted(fixture_dir.rglob("*.json")):
        if path.name == "index.json":
            continue
        raw = json.loads(path.read_text(encoding="utf-8"))
        response_json: Any = raw.get("response", {}).get("json", raw)
        try:
            dto_type.model_validate(response_json)
            results.append(
                ContractValidationResult(fixture_path=path, dto_type=dto_type.__name__, ok=True)
            )
        except ValidationError as error:
            results.append(
                ContractValidationResult(
                    fixture_path=path,
                    dto_type=dto_type.__name__,
                    ok=False,
                    error=str(error),
                )
            )
    return results