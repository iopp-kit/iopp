from __future__ import annotations

from iopp.history.models import ProtectedFieldMode, RetentionClass
from iopp.history.retention import RetentionRegistry


def test_retention_registry_with_named_class_returns_hot_window() -> None:
    registry = RetentionRegistry(
        [
            RetentionClass(
                name="hot-only",
                hot_days=180,
                archive_required=False,
                protected_field_mode=ProtectedFieldMode.CHANGED_ONLY,
            )
        ]
    )

    decision = registry.resolve(class_name="hot-only", table_name="iopp_model_history")

    assert decision.hot_window_days == 180
    assert decision.archive_required is False
    assert decision.manifest is None
