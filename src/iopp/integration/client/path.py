"""Substitute ``{param}`` tokens in REST path templates."""

from __future__ import annotations

from typing import Any
from urllib.parse import quote


def apply_path_params(
    template_path: str,
    parameters: dict[str, Any] | None,
) -> tuple[str, dict[str, Any]]:
    params = dict(parameters or {})
    path = template_path
    for key, value in list(params.items()):
        token = "{" + key + "}"
        if token in path:
            path = path.replace(token, quote(str(value), safe=""))
            params.pop(key)
    return path, params