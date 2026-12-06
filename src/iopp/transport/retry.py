from __future__ import annotations

import asyncio
from collections.abc import Awaitable, Callable
from contextvars import ContextVar, Token
from dataclasses import dataclass
from time import monotonic
from typing import TypeVar

from pydantic import BaseModel, ConfigDict, Field

from iopp.transport.errors import IntegrationError, IntegrationErrorKind

T = TypeVar("T")

_FAST_RETRY_MODE: ContextVar[bool] = ContextVar("iopp_fast_retry_mode", default=False)


def enable_fast_retry_mode() -> Token[bool]:
    return _FAST_RETRY_MODE.set(True)


def reset_fast_retry_mode(token: Token[bool]) -> None:
    _FAST_RETRY_MODE.reset(token)


def fast_retry_mode_enabled() -> bool:
    return _FAST_RETRY_MODE.get()


def parse_retry_after(value: str | float | None) -> float | None:
    if value is None:
        return None
    try:
        delay = float(value)
    except ValueError:
        return None
    if delay < 0:
        return None
    return delay


class RetryPolicy(BaseModel):
    """Bounded retry policy for provider calls.

    The default wall-clock budget stays intentionally small so it can remain below
    a typical worker lease.
    """

    model_config = ConfigDict(frozen=True)

    max_attempts: int = Field(default=3, ge=1)
    max_elapsed_s: float = Field(default=10.0, gt=0)
    retryable: frozenset[IntegrationErrorKind] = frozenset(
        {
            IntegrationErrorKind.TRANSIENT,
            IntegrationErrorKind.RATE_LIMITED,
        }
    )


@dataclass(slots=True)
class RetryDecision:
    should_retry: bool
    delay_s: float = 0.0
    reason: str = "policy"


def evaluate_retry(
    error: IntegrationError,
    *,
    attempt: int,
    started_at: float,
    policy: RetryPolicy,
) -> RetryDecision:
    if attempt >= policy.max_attempts:
        return RetryDecision(should_retry=False, reason="attempt-cap")
    if error.kind not in policy.retryable or not error.retryable:
        return RetryDecision(should_retry=False, reason="non-retryable")

    retry_after = parse_retry_after(error.retry_after_s)
    elapsed_s = monotonic() - started_at
    remaining_budget_s = policy.max_elapsed_s - elapsed_s
    if remaining_budget_s <= 0:
        return RetryDecision(should_retry=False, reason="budget-exhausted")
    if fast_retry_mode_enabled():
        return RetryDecision(should_retry=True, delay_s=0.0, reason="fast-retry-mode")

    delay_s = min(retry_after or 0.0, remaining_budget_s)
    if retry_after is not None and retry_after > remaining_budget_s:
        return RetryDecision(should_retry=False, reason="retry-after-exceeds-budget")
    return RetryDecision(should_retry=True, delay_s=delay_s)


def run_with_retry_sync(
    operation: Callable[[], T],
    *,
    policy: RetryPolicy,
    sleep: Callable[[float], None] | None = None,
) -> T:
    started_at = monotonic()
    sleep_func = sleep or (lambda _: None)
    attempt = 0
    while True:
        attempt += 1
        try:
            return operation()
        except IntegrationError as error:
            decision = evaluate_retry(
                error,
                attempt=attempt,
                started_at=started_at,
                policy=policy,
            )
            if not decision.should_retry:
                raise
            sleep_func(decision.delay_s)


async def run_with_retry_async(
    operation: Callable[[], Awaitable[T]],
    *,
    policy: RetryPolicy,
    sleep: Callable[[float], Awaitable[None]] | None = None,
) -> T:
    started_at = monotonic()
    sleep_func = sleep or asyncio.sleep
    attempt = 0
    while True:
        attempt += 1
        try:
            return await operation()
        except IntegrationError as error:
            decision = evaluate_retry(
                error,
                attempt=attempt,
                started_at=started_at,
                policy=policy,
            )
            if not decision.should_retry:
                raise
            if decision.delay_s > 0:
                await sleep_func(decision.delay_s)
