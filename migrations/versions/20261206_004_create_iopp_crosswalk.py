from __future__ import annotations

from sqlalchemy import text
from sqlalchemy.engine import Connection


def upgrade(connection: Connection) -> None:
    connection.execute(
        text(
            """
            CREATE TABLE IF NOT EXISTS iopp_crosswalk (
                id VARCHAR(36) PRIMARY KEY,
                provider VARCHAR(128) NOT NULL,
                entity VARCHAR(128) NOT NULL,
                scope_key VARCHAR(256) NOT NULL,
                external_id_kind VARCHAR(64) NOT NULL DEFAULT 'primary',
                external_id VARCHAR(512) NOT NULL,
                internal_id VARCHAR(36) NOT NULL,
                status VARCHAR(32) NOT NULL,
                match_method VARCHAR(32) NOT NULL,
                match_score FLOAT,
                matched_by VARCHAR(128) NOT NULL,
                matched_at TIMESTAMP NOT NULL,
                superseded_by_id VARCHAR(36),
                correlation_id VARCHAR(128),
                updated_at TIMESTAMP NOT NULL
            )
            """
        )
    )
    connection.execute(
        text(
            """
            CREATE UNIQUE INDEX IF NOT EXISTS uq_crosswalk_active_external
            ON iopp_crosswalk (
                provider, entity, scope_key, external_id_kind, external_id
            )
            WHERE status = 'active'
            """
        )
    )
    connection.execute(
        text(
            """
            CREATE INDEX IF NOT EXISTS ix_crosswalk_internal
            ON iopp_crosswalk (entity, internal_id, provider)
            """
        )
    )