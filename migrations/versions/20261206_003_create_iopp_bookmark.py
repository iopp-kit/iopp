from __future__ import annotations

from sqlalchemy import text
from sqlalchemy.engine import Connection


def upgrade(connection: Connection) -> None:
    connection.execute(
        text(
            """
            CREATE TABLE IF NOT EXISTS iopp_bookmark (
                provider VARCHAR(128) NOT NULL,
                resource VARCHAR(128) NOT NULL,
                mode VARCHAR(32) NOT NULL,
                position JSON NOT NULL,
                overlap_seconds FLOAT NOT NULL,
                last_success_at TIMESTAMP NOT NULL,
                updated_at TIMESTAMP NOT NULL,
                CONSTRAINT pk_iopp_bookmark PRIMARY KEY (provider, resource, mode),
                CONSTRAINT uq_bookmark_provider_resource_mode UNIQUE (provider, resource, mode)
            )
            """
        )
    )
