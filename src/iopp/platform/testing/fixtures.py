from __future__ import annotations

import json
from pathlib import Path
from typing import Any

from pydantic import BaseModel, ConfigDict, Field


class FixtureRequest(BaseModel):
    model_config = ConfigDict(extra="forbid", frozen=True)

    method: str
    path: str
    query: dict[str, str] | None = None
    body_json: object | None = None


class FixtureResponse(BaseModel):
    model_config = ConfigDict(extra="forbid", frozen=True, populate_by_name=True)

    status: int
    headers: dict[str, str] | None = None
    body: object = Field(default_factory=dict, alias="json")


class FixtureRecord(BaseModel):
    model_config = ConfigDict(extra="forbid", frozen=True)

    request: FixtureRequest
    response: FixtureResponse
    sequence: int | None = None


class FixtureCatalog(BaseModel):
    model_config = ConfigDict(frozen=True)

    root: Path
    records: tuple[FixtureRecord, ...]
    strict_order: bool = False


def load_fixture_catalog(root: Path) -> FixtureCatalog:
    records: list[FixtureRecord] = []
    for path in sorted(root.rglob("*.json")):
        if path.name == "index.json":
            continue
        payload = json.loads(path.read_text(encoding="utf-8"))
        records.append(FixtureRecord.model_validate(payload))
    strict_order = False
    index = root / "index.json"
    if index.exists():
        meta = json.loads(index.read_text(encoding="utf-8"))
        strict_order = bool(meta.get("strict_order", False))
    return FixtureCatalog(root=root, records=tuple(records), strict_order=strict_order)


def match_request(
    record: FixtureRecord,
    method: str,
    path: str,
    query: dict[str, str] | None,
    body_json: object | None = None,
) -> bool:
    if record.request.method.upper() != method.upper():
        return False
    if record.request.path != path:
        return False
    if record.request.query is not None:
        if query is None:
            return False
        for key, value in record.request.query.items():
            if query.get(key) != value:
                return False
    if record.request.body_json is not None and record.request.body_json != body_json:
        return False
    return True


def _load_request_body_json(request: Any) -> object | None:
    content = getattr(request, "content", None)
    if content in (None, b"", ""):
        return None
    if isinstance(content, str):
        body = content.encode("utf-8")
    elif isinstance(content, bytes):
        body = content
    else:
        return None
    try:
        return json.loads(body)
    except json.JSONDecodeError:
        return None


def match_httpx_request(record: FixtureRecord, request: Any) -> bool:
    method = str(getattr(request, "method", ""))
    url = getattr(request, "url", None)
    path = str(url.path) if url is not None else ""
    query = dict(url.params) if url is not None and hasattr(url, "params") else None
    body_json = _load_request_body_json(request)
    return match_request(record, method, path, query, body_json)