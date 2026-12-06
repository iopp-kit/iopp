from __future__ import annotations

from dataclasses import dataclass, field
from uuid import UUID, uuid4

from iopp.crosswalk.models import CrosswalkRow, CrosswalkStatus, MatchMethod
from iopp.crosswalk.outcomes import Found, NotFound, ResolutionOutcome

from iopp._persistence import utcnow


@dataclass(slots=True)
class InMemoryCrosswalkStore:
    rows: list[CrosswalkRow] = field(default_factory=list)

    def lookup_by_external(
        self,
        provider: str,
        entity: str,
        scope_key: str,
        external_id: str,
        *,
        external_id_kind: str = "primary",
    ) -> ResolutionOutcome:
        for row in self.rows:
            if (
                row.provider == provider
                and row.entity == entity
                and row.scope_key == scope_key
                and row.external_id_kind == external_id_kind
                and row.external_id == external_id
                and row.status is CrosswalkStatus.ACTIVE
            ):
                return Found(internal_id=row.internal_id)
        return NotFound(external_id=external_id)

    def lookup_by_internal(
        self,
        internal_id: UUID,
        provider: str,
        entity: str,
    ) -> list[CrosswalkRow]:
        return [
            row
            for row in self.rows
            if row.internal_id == internal_id and row.provider == provider and row.entity == entity
        ]

    def link_active(
        self,
        *,
        provider: str,
        entity: str,
        scope_key: str,
        external_id: str,
        internal_id: UUID,
        match_method: MatchMethod,
        matched_by: str,
        external_id_kind: str = "primary",
        match_score: float | None = None,
        correlation_id: str | None = None,
    ) -> CrosswalkRow:
        for row in self.rows:
            if (
                row.provider == provider
                and row.entity == entity
                and row.scope_key == scope_key
                and row.external_id_kind == external_id_kind
                and row.external_id == external_id
                and row.status is CrosswalkStatus.ACTIVE
            ):
                return row
        now = utcnow()
        row = CrosswalkRow(
            id=uuid4(),
            provider=provider,
            entity=entity,
            scope_key=scope_key,
            external_id_kind=external_id_kind,
            external_id=external_id,
            internal_id=internal_id,
            status=CrosswalkStatus.ACTIVE,
            match_method=match_method,
            match_score=match_score,
            matched_by=matched_by,
            matched_at=now,
            correlation_id=correlation_id,
            updated_at=now,
        )
        self.rows.append(row)
        return row

    def archive_provider(self, provider: str) -> int:
        count = 0
        for index, row in enumerate(self.rows):
            if row.provider == provider and row.status is CrosswalkStatus.ACTIVE:
                self.rows[index] = row.model_copy(update={"status": CrosswalkStatus.RETIRED})
                count += 1
        return count