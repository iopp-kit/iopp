from __future__ import annotations

from collections.abc import Callable
from uuid import UUID

from iopp.integration.governance.peers.crosswalk.models import CrosswalkRow, MatchMethod
from iopp.integration.governance.peers.crosswalk.store import CrosswalkStore
from iopp.integration.replication.state.ids import ensure_correlation_id


def link_after_push_create(
    store: CrosswalkStore,
    *,
    push_succeeded: bool,
    provider: str,
    entity: str,
    scope_key: str,
    external_id: str,
    internal_id: UUID,
    matched_by: str,
    match_method: MatchMethod = MatchMethod.CREATED_BY_US,
    correlation_id: str | None = None,
) -> CrosswalkRow | None:
    """Create crosswalk row only after successful outbound push (002 boundary)."""
    if not push_succeeded:
        return None
    return store.link_active(
        provider=provider,
        entity=entity,
        scope_key=scope_key,
        external_id=external_id,
        internal_id=internal_id,
        match_method=match_method,
        matched_by=matched_by,
        correlation_id=ensure_correlation_id(correlation_id),
    )


PushApplyFn = Callable[[], bool]