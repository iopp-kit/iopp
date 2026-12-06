from __future__ import annotations

from dataclasses import dataclass
from datetime import datetime, timedelta
from enum import StrEnum

from iopp.transport.errors import IntegrationError, IntegrationErrorKind


class CircuitPhase(StrEnum):
    CLOSED = "closed"
    OPEN = "open"
    HALF_OPEN = "half_open"


@dataclass(slots=True)
class CircuitState:
    """Simple per-host circuit breaker state."""

    phase: CircuitPhase = CircuitPhase.CLOSED
    consecutive_failures: int = 0
    failure_threshold: int = 3
    recovery_timeout: timedelta = timedelta(seconds=30)
    opened_at: datetime | None = None

    def before_request(self, now: datetime) -> None:
        if self.phase is CircuitPhase.OPEN:
            assert self.opened_at is not None
            if now - self.opened_at >= self.recovery_timeout:
                self.phase = CircuitPhase.HALF_OPEN
                return
            raise IntegrationError(
                kind=IntegrationErrorKind.TRANSIENT,
                message="Circuit is open for host",
                retryable_override=False,
            )

    def record_success(self) -> None:
        self.phase = CircuitPhase.CLOSED
        self.consecutive_failures = 0
        self.opened_at = None

    def record_failure(self, now: datetime) -> None:
        self.consecutive_failures += 1
        if self.consecutive_failures >= self.failure_threshold:
            self.phase = CircuitPhase.OPEN
            self.opened_at = now
