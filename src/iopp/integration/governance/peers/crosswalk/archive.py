from __future__ import annotations

from uuid import UUID

from sqlalchemy import select

from iopp.integration.governance.peers.crosswalk.models import CrosswalkStatus
from iopp.integration.governance.peers.crosswalk.store import (
    CrosswalkStore,
    CrosswalkTable,
    SqlCrosswalkStore,
)


def retire_provider(store: CrosswalkStore, provider: str) -> int:
    return store.archive_provider(provider)


def find_by_external(
    store: SqlCrosswalkStore,
    *,
    provider: str,
    entity: str,
    scope_key: str,
    external_id: str,
) -> list[tuple[str, str]]:
    with store.session() as session:
        rows = session.execute(
            select(CrosswalkTable).where(
                CrosswalkTable.provider == provider,
                CrosswalkTable.entity == entity,
                CrosswalkTable.scope_key == scope_key,
                CrosswalkTable.external_id == external_id,
                CrosswalkTable.status == CrosswalkStatus.ACTIVE,
            )
        ).scalars()
        return [
            (row.internal_id, row.updated_at.isoformat())
            for row in rows
        ]


def find_by_internal(
    store: CrosswalkStore,
    *,
    internal_id: UUID,
    provider: str,
    entity: str,
) -> list[tuple[str, str]]:
    return [
        (row.external_id, row.updated_at.isoformat())
        for row in store.lookup_by_internal(internal_id, provider, entity)
    ]