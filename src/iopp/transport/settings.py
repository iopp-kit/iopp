from __future__ import annotations

from enum import StrEnum
from typing import Literal

from pydantic import BaseModel, ConfigDict, Field
from pydantic_settings import BaseSettings, SettingsConfigDict


class TrustStore(StrEnum):
    OS = "os"
    CERTIFI = "certifi"


class TransportSettings(BaseModel):
    """Validated transport defaults shared by all provider integrations."""

    model_config = ConfigDict(frozen=True)

    connect_timeout_s: float = Field(default=3.0, gt=0)
    read_timeout_s: float = Field(default=30.0, gt=0)
    write_timeout_s: float = Field(default=10.0, gt=0)
    pool_timeout_s: float = Field(default=5.0, gt=0)
    max_connections: int = Field(default=20, gt=0)
    trust_store: TrustStore = TrustStore.OS
    user_agent: str = Field(default="iopp/0.1.0", min_length=1)


class BaseIntegrationSettings(BaseSettings):
    """Base settings object for integrations that opt into the shared transport.

    Pin vendor API revisions by mixing in ``iopp.models.revision.ApiRevisionFields``
    on the provider settings subclass (validated at startup).
    """

    model_config = SettingsConfigDict(extra="allow", validate_default=True)

    transport: TransportSettings = Field(default_factory=TransportSettings)
    observability_enabled: bool = False
    otel_enabled: bool = False
    lane: Literal["pull", "push", "receive"] = "pull"
