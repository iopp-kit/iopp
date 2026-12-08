"""Structured integration HTTP call logging (no response bodies)."""

from __future__ import annotations

import logging
from dataclasses import dataclass


@dataclass(frozen=True)
class HttpLogEvent:
  service_name: str
  operation: str
  outcome: str
  http_status: int | None = None
  source_id: str | None = None


def log_integration_call(
  *,
  service_name: str,
  operation: str,
  outcome: str,
  http_status: int | None = None,
  source_id: str | None = None,
  logger: logging.Logger | None = None,
) -> None:
  log = logger or logging.getLogger(service_name)
  parts = [
    f"integration_http service={service_name}",
    f"operation={operation}",
    f"outcome={outcome}",
  ]
  if http_status is not None:
    parts.append(f"http_status={http_status}")
  if source_id:
    parts.append(f"source_id={source_id}")
  log.info(" ".join(parts))


def source_id_from_path_template(route: str | None, resolved_path: str) -> str | None:
  """Return the first substituted path segment when ``route`` uses ``{param}`` tokens."""
  if not route or "{" not in route:
    return None
  template_parts = route.strip("/").split("/")
  path_parts = resolved_path.strip("/").split("/")
  if len(template_parts) != len(path_parts):
    return None
  for template, segment in zip(template_parts, path_parts, strict=False):
    if template.startswith("{") and template.endswith("}"):
      return segment[:64]
  return None