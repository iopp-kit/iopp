from __future__ import annotations

from typing import Protocol

from pydantic import BaseModel, model_validator


class ApiRevisionFields(BaseModel):
    """Mixin fields for pinning a vendor API revision on provider settings."""

    api_revision: str = ""
    api_revision_required: bool = True
    revision_header: str | None = None

    @model_validator(mode="after")
    def _require_revision_when_flagged(self) -> ApiRevisionFields:
        if self.api_revision_required and not self.api_revision.strip():
            raise ValueError("api_revision is required when api_revision_required is true")
        return self


class HasApiRevision(Protocol):
    api_revision: str
    api_revision_required: bool
    revision_header: str | None


def revision_headers(settings: HasApiRevision | object) -> dict[str, str]:
    """Return default headers carrying the pinned API revision, if configured."""
    revision = getattr(settings, "api_revision", None)
    if not isinstance(revision, str) or not revision.strip():
        return {}
    header_name = getattr(settings, "revision_header", None)
    if isinstance(header_name, str) and header_name.strip():
        return {header_name.strip(): revision.strip()}
    return {}


def revision_query_params(settings: HasApiRevision | object) -> dict[str, str]:
    """Query-param revision surface when no revision_header is set."""
    revision = getattr(settings, "api_revision", None)
    if not isinstance(revision, str) or not revision.strip():
        return {}
    header_name = getattr(settings, "revision_header", None)
    if isinstance(header_name, str) and header_name.strip():
        return {}
    return {"api_version": revision.strip()}


def merge_revision_metadata(
    settings: HasApiRevision | object,
    *,
    headers: dict[str, str] | None = None,
    params: dict[str, str] | None = None,
) -> tuple[dict[str, str], dict[str, str]]:
    """Single-surface applicator: revision via header when named, else default query param."""
    merged_headers = dict(headers or {})
    merged_headers.update(revision_headers(settings))
    merged_params = dict(params or {})
    for key, value in revision_query_params(settings).items():
        merged_params.setdefault(key, value)
    return merged_headers, merged_params