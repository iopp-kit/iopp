from __future__ import annotations

import pytest
from iopp.history.models import ProtectedFieldMode, RetentionClass
from iopp.history.retention import HistoryConfigurationError, RetentionRegistry, archive_decision


def test_retention_registry_with_archive_class_and_missing_manifest_raises_error() -> None:
    registry = RetentionRegistry(
        [
            RetentionClass(
                name="audit-archive",
                hot_days=730,
                archive_required=True,
                protected_field_mode=ProtectedFieldMode.MASK,
            )
        ]
    )

    with pytest.raises(HistoryConfigurationError):
        archive_decision(
            registry=registry,
            class_name="audit-archive",
            table_name="iopp_model_history_2024_01",
        )
