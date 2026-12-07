from __future__ import annotations

from iopp.testing.retry import enable_fast_retries

from iopp.transport.errors import IntegrationError, IntegrationErrorKind
from iopp.transport.retry import RetryPolicy, run_with_retry_sync


def test_fast_retries_with_enable_fast_retries_never_sleeps() -> None:
    sleeps: list[float] = []
    attempts = {"n": 0}

    def operation() -> str:
        attempts["n"] += 1
        if attempts["n"] < 3:
            raise IntegrationError(
                kind=IntegrationErrorKind.TRANSIENT,
                message="transient",
                retryable_override=True,
            )
        return "done"

    with enable_fast_retries():
        result = run_with_retry_sync(
            operation,
            policy=RetryPolicy(max_attempts=5, max_elapsed_s=30.0),
            sleep=lambda delay: sleeps.append(delay),
        )

    assert result == "done"
    assert all(delay == 0.0 for delay in sleeps)


def test_fast_retries_with_retry_after_hint_keeps_delay_at_zero() -> None:
    sleeps: list[float] = []
    attempts = {"n": 0}

    def operation() -> str:
        attempts["n"] += 1
        if attempts["n"] < 3:
            raise IntegrationError(
                kind=IntegrationErrorKind.RATE_LIMITED,
                message="retry later",
                retry_after_s=30.0,
            )
        return "done"

    with enable_fast_retries():
        result = run_with_retry_sync(
            operation,
            policy=RetryPolicy(max_attempts=5, max_elapsed_s=1.0),
            sleep=lambda delay: sleeps.append(delay),
        )

    assert result == "done"
    assert sleeps == [0.0, 0.0]