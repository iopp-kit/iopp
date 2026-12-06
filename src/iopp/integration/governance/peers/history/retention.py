from __future__ import annotations

from collections.abc import Iterable

from iopp.integration.governance.peers.history.models import (
    HistoryArchiveManifest,
    ProtectedFieldMode,
    RetentionClass,
    RetentionDecision,
)

# Blueprint §15 default hot window before detach/export (24 months).
DEFAULT_HOT_WINDOW_DAYS = 730
DEFAULT_RETENTION_CLASS_NAME = "standard"


def default_retention_class(
    *,
    name: str = DEFAULT_RETENTION_CLASS_NAME,
    protected_field_mode: ProtectedFieldMode = ProtectedFieldMode.MASK,
) -> RetentionClass:
    return RetentionClass(
        name=name,
        hot_days=DEFAULT_HOT_WINDOW_DAYS,
        archive_required=True,
        protected_field_mode=protected_field_mode,
    )


class HistoryConfigurationError(ValueError):
    """Raised when history retention configuration is incomplete or inconsistent."""


class RetentionRegistry:
    def __init__(self, retention_classes: Iterable[RetentionClass] = ()) -> None:
        self._retention_classes: dict[str, RetentionClass] = {}
        for retention_class in retention_classes:
            self.register(retention_class)

    def register(self, retention_class: RetentionClass) -> None:
        if retention_class.name in self._retention_classes:
            raise HistoryConfigurationError(
                f"retention class {retention_class.name!r} is already registered"
            )
        self._retention_classes[retention_class.name] = retention_class

    def resolve(
        self,
        *,
        class_name: str,
        table_name: str,
        manifest: HistoryArchiveManifest | None = None,
    ) -> RetentionDecision:
        retention_class = self._retention_classes.get(class_name)
        if retention_class is None:
            raise HistoryConfigurationError(f"unknown retention class {class_name!r}")
        if retention_class.archive_required:
            if manifest is None:
                raise HistoryConfigurationError(
                    f"retention class {class_name!r} requires an archive manifest"
                )
            if manifest.retention_class != retention_class.name:
                raise HistoryConfigurationError(
                    "archive manifest retention_class does not match the requested class"
                )
            if manifest.table_name != table_name:
                raise HistoryConfigurationError(
                    "archive manifest table_name does not match the requested table"
                )
        return RetentionDecision(
            table_name=table_name,
            retention_class=retention_class,
            hot_window_days=retention_class.hot_days,
            archive_required=retention_class.archive_required,
            protected_field_mode=retention_class.protected_field_mode,
            manifest=manifest,
        )


def archive_decision(
    *,
    registry: RetentionRegistry,
    class_name: str,
    table_name: str,
    manifest: HistoryArchiveManifest | None = None,
) -> RetentionDecision:
    return registry.resolve(class_name=class_name, table_name=table_name, manifest=manifest)
