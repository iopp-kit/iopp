from __future__ import annotations

from typing import Protocol

from iopp.integration.replication.state.inbox.store import InboxRow, InboxStore


class InboxHandler(Protocol):
    def __call__(self, row: InboxRow) -> None: ...


class ProcessInboxRowDispatcher(Protocol):
    def __call__(self, row_id: str) -> None: ...


def process_claimed_rows(store: InboxStore, handler: InboxHandler, *, limit: int = 100) -> int:
    processed = 0
    for row in store.claim_for_processing(limit):
        try:
            handler(row)
        except Exception as error:
            store.mark_failed(row.id, error)
            continue
        store.mark_processed(row.id)
        processed += 1
    return processed
