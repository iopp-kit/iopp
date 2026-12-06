from __future__ import annotations

from datetime import UTC, datetime

from iopp.history.models import HistoryArchiveManifest, ProtectedFieldMode, RetentionClass
from iopp.history.retention import RetentionRegistry, archive_decision


def test_retention_policy_with_archive_manifest_returns_protected_field_mode() -> None:
    registry = RetentionRegistry(
        [
            RetentionClass(
                name="sensitive-archive",
                hot_days=365,
                archive_required=True,
                protected_field_mode=ProtectedFieldMode.HASH,
            )
        ]
    )
    manifest = HistoryArchiveManifest(
        retention_class="sensitive-archive",
        table_name="iopp_model_history_2025_01",
        exported_at=datetime(2026, 12, 6, tzinfo=UTC),
        checksum_ref="sha256:abc123",
        object_ref="s3://history/2025-01.jsonl",
    )

    decision = archive_decision(
        registry=registry,
        class_name="sensitive-archive",
        table_name="iopp_model_history_2025_01",
        manifest=manifest,
    )

    assert decision.protected_field_mode is ProtectedFieldMode.HASH
    assert decision.manifest == manifest
