from __future__ import annotations

import hashlib
import json
from collections.abc import Mapping, Sequence
from typing import Protocol

from pydantic import BaseModel


class SyncState(Protocol):
    provider: str
    entity: str
    internal_id: str
    last_pushed_hash: str | None
    last_pulled_hash: str | None
    last_change_actor: str | None


def _canonicalize(value: object) -> object:
    if isinstance(value, BaseModel):
        return _canonicalize(value.model_dump(mode="json"))
    if isinstance(value, Mapping):
        return {
            str(key): _canonicalize(item)
            for key, item in sorted(value.items(), key=lambda pair: str(pair[0]))
        }
    if isinstance(value, Sequence) and not isinstance(value, (bytes, bytearray, str)):
        return [_canonicalize(item) for item in value]
    return value


def content_hash(mapped_payload: object) -> str:
    canonical = _canonicalize(mapped_payload)
    encoded = json.dumps(
        canonical,
        ensure_ascii=True,
        separators=(",", ":"),
        sort_keys=True,
    ).encode("utf-8")
    return hashlib.sha256(encoded).hexdigest()


def should_push(
    sync_state: SyncState | None,
    outgoing_payload: object,
    change_actor: str | None,
    provider: str,
) -> bool:
    if change_actor == f"integration:{provider}":
        return False
    if sync_state is None:
        return True
    return content_hash(outgoing_payload) != sync_state.last_pulled_hash


def is_echo(sync_state: SyncState | None, incoming_payload: object) -> bool:
    if sync_state is None or sync_state.last_pushed_hash is None:
        return False
    return content_hash(incoming_payload) == sync_state.last_pushed_hash
