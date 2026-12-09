"""Deterministic idempotency keys for provider HTTP requests (not DB outbox row keys)."""

from __future__ import annotations


def make_idempotency_key(outbox_id: str, op: str) -> str:
  key = f"{outbox_id}:{op}"
  return key[:255]