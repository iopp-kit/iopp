from __future__ import annotations

from sqlalchemy import text
from sqlalchemy.engine import Connection


def upgrade(connection: Connection) -> None:
    connection.execute(
        text(
            """
            CREATE TABLE IF NOT EXISTS iopp_outbox (
                id VARCHAR(36) PRIMARY KEY,
                provider VARCHAR(128) NOT NULL,
                operation VARCHAR(128) NOT NULL,
                correlation_id VARCHAR(128) NOT NULL,
                idempotency_key VARCHAR(128) NOT NULL UNIQUE,
                payload_ref JSON NOT NULL,
                state VARCHAR(32) NOT NULL,
                attempts INTEGER NOT NULL DEFAULT 0,
                last_error_kind VARCHAR(64),
                created_at TIMESTAMP NOT NULL,
                updated_at TIMESTAMP NOT NULL
            )
            """
        )
    )
