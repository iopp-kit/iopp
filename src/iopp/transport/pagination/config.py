from __future__ import annotations

from enum import StrEnum

from pydantic import BaseModel, ConfigDict


class PaginationStrategy(StrEnum):
    CURSOR = "cursor"
    OFFSET = "offset"
    PAGE_TOKEN = "page_token"
    LINK_HEADER = "link_header"


class PaginatedListConfig(BaseModel):
    model_config = ConfigDict(frozen=True)

    strategy: PaginationStrategy
    cursor_jsonpath: str | None = None
    page_size_param: str | None = None
