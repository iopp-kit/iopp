from __future__ import annotations

from sqlalchemy import text
from sqlalchemy.engine import Connection


def upgrade(connection: Connection) -> None:
    connection.execute(
        text(
            """
            CREATE TABLE IF NOT EXISTS iopp_webhook_inbox (
                id VARCHAR(36) PRIMARY KEY,
                provider VARCHAR(128) NOT NULL,
                delivery_id VARCHAR(256) NOT NULL,
                correlation_id VARCHAR(128) NOT NULL,
                received_at TIMESTAMP NOT NULL,
                tolerance_deadline TIMESTAMP NOT NULL,
                processing_state VARCHAR(32) NOT NULL,
                payload_storage TEXT NOT NULL,
                CONSTRAINT uq_inbox_provider_delivery UNIQUE (provider, delivery_id)
            )
            """
        )
    )
    connection.execute(
        text(
            """
            CREATE TABLE IF NOT EXISTS iopp_webhook_subscription (
                provider VARCHAR(128) PRIMARY KEY,
                external_subscription_id VARCHAR(256) NOT NULL,
                last_verified_at TIMESTAMP,
                healthy BOOLEAN NOT NULL DEFAULT TRUE
            )
            """
        )
    )
