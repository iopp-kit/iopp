from __future__ import annotations

from datetime import timedelta

from sqlalchemy import delete

from iopp._persistence import utcnow
from iopp.integration.replication.state.inbox.store import InboxRow, InboxStore


def purge_expired_rows(
    store: InboxStore,
    *,
    retention_days: int,
    tolerance_margin: timedelta,
) -> int:
    if timedelta(days=retention_days) <= tolerance_margin:
        raise ValueError("retention_days must exceed verification tolerance margin")

    cutoff = utcnow() - timedelta(days=retention_days)
    with store.session() as session:
        result = session.execute(delete(InboxRow).where(InboxRow.received_at < cutoff))
        session.commit()
        return int(result.rowcount or 0)
