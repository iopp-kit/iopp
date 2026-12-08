"""Serialize request bodies for provider writes."""

from __future__ import annotations

from pydantic import BaseModel


def write_json(body: BaseModel | dict | None) -> dict | None:
    if body is None:
        return None
    if isinstance(body, BaseModel):
        return body.model_dump(by_alias=True, exclude_none=True)
    return body