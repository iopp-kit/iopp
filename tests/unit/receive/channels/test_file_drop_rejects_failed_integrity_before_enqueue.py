from __future__ import annotations

from pathlib import Path

from iopp.receive.channels import (
    FileDropDescriptor,
    FileDropIntakeReady,
    FileDropIntegrityFailure,
    IntakePutAccepted,
    prepare_file_drop_intake,
    put_intake_envelope,
)
from iopp.state.inbox.store import InboxRow, InboxStore
from sqlalchemy import func, select


def test_file_drop_when_checksum_mismatch_rejects_before_enqueue(tmp_path: Path) -> None:
    store = InboxStore.from_url(f"sqlite:///{tmp_path / 'file-drop.db'}")
    descriptor = FileDropDescriptor(
        drop_id="batch-1",
        manifest_ref="manifests/batch-1.json",
        integrity_check="checksum",
        integrity_value="sha256:expected",
    )
    outcome = prepare_file_drop_intake(
        provider="acme",
        descriptor=descriptor,
        correlation_ref="corr-1",
        payload_ref="storage://drops/batch-1",
        computed_checksum="sha256:actual",
    )
    assert isinstance(outcome, FileDropIntegrityFailure)

    with store.session() as session:
        count = session.scalar(select(func.count()).select_from(InboxRow))
    assert count == 0


def test_file_drop_when_integrity_passes_creates_inbox_row(tmp_path: Path) -> None:
    store = InboxStore.from_url(f"sqlite:///{tmp_path / 'file-drop-ok.db'}")
    descriptor = FileDropDescriptor(
        drop_id="batch-2",
        manifest_ref=None,
        integrity_check="trusted_path",
        integrity_value=None,
    )
    prepared = prepare_file_drop_intake(
        provider="acme",
        descriptor=descriptor,
        correlation_ref="corr-2",
        payload_ref="storage://drops/batch-2",
    )
    assert isinstance(prepared, FileDropIntakeReady)
    put_outcome = put_intake_envelope(store, prepared.envelope, body=b'{"rows":1}')
    assert isinstance(put_outcome, IntakePutAccepted)