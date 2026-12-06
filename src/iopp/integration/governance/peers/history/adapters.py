from __future__ import annotations

from collections.abc import Collection, Mapping

from iopp.integration.governance.peers.history.models import AdapterChoice

DEFAULT_IGNORED_FIELDS = frozenset(
    {
        "updated_at",
        "last_seen_at",
        "provider_etag",
        "synced_at",
    }
)

DEFAULT_ADAPTER_CHOICE = AdapterChoice(
    preferred="generic-history-change-event-trigger",
    compatibility_gate=(
        "Default kit path: generic history.change_event JSONB trigger plus context setter. "
        "When opting into django-pghistory, run django-pghistory and django-pgtrigger test suites "
        "plus application migration tests on the target stack; for Django 6.1+ assume a maintained "
        "fork pin (spec 013)."
    ),
    fallback_order=(
        "generic-history-change-event-trigger",
        "fork-pinned-pgtrigger-pghistory",
        "django-simple-history-with-update-lint",
    ),
)


def diff_business_fields(
    before: Mapping[str, object] | None,
    after: Mapping[str, object] | None,
    *,
    ignored_fields: Collection[str] = DEFAULT_IGNORED_FIELDS,
) -> dict[str, str]:
    ignored = frozenset(ignored_fields)
    before_map = before or {}
    after_map = after or {}
    changed: dict[str, str] = {}
    for field_name in sorted(set(before_map) | set(after_map)):
        if field_name in ignored:
            continue
        if before_map.get(field_name) == after_map.get(field_name):
            continue
        changed[field_name] = "changed"
    return changed


def is_bookkeeping_only_change(
    before: Mapping[str, object] | None,
    after: Mapping[str, object] | None,
    *,
    ignored_fields: Collection[str] = DEFAULT_IGNORED_FIELDS,
) -> bool:
    return not diff_business_fields(before, after, ignored_fields=ignored_fields)
