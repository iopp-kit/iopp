"""Generic provider wire payload helpers: list normalization and pydantic row validation."""

from __future__ import annotations

from typing import Any

from pydantic import BaseModel, ValidationError

from iopp.integration.governance.base.models.errors import MappingError


def as_rows(payload: Any) -> list[dict[str, Any]]:
    if isinstance(payload, list):
        return [row for row in payload if isinstance(row, dict)]
    if isinstance(payload, dict):
        for key in ("items", "data", "rows"):
            rows = payload.get(key)
            if isinstance(rows, list):
                return [row for row in rows if isinstance(row, dict)]
        return [payload]
    return []


def parse_row(model: type[BaseModel], raw: object) -> BaseModel:
    if isinstance(raw, model):
        return raw
    if not isinstance(raw, dict):
        raise MappingError("row_not_dict")
    try:
        return model.model_validate(raw)
    except ValidationError as exc:
        raise MappingError(str(exc)[:255]) from exc


def parse_rows(model: type[BaseModel], payload: object) -> list[BaseModel]:
    return [parse_row(model, item) for item in as_rows(payload)]


def parse_single(model: type[BaseModel], payload: object) -> BaseModel:
    if isinstance(payload, dict):
        return parse_row(model, payload)
    rows = as_rows(payload)
    if not rows:
        raise MappingError("empty_response")
    return parse_row(model, rows[0])