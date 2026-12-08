"""Per-route spacing before outbound HTTP (client-side politeness)."""

from __future__ import annotations

import time
from threading import Lock

from iopp.transport.rate_limit import local_rate_limited_error


class RouteIntervalLimiter:
    """Token-bucket per route template with optional minimum spacing between calls."""

    def __init__(self, per_second: float = 5.0, *, min_intervals: dict[str, float] | None = None) -> None:
        self.per_second = per_second
        self._min_intervals = dict(min_intervals or {})
        self._stamps: dict[str, list[float]] = {}
        self._lock = Lock()

    def wait(self, route_template: str) -> bool:
        """Return False if still over capacity after a short wait."""
        min_interval = self._min_intervals.get(route_template, 0.0)
        with self._lock:
            now = time.monotonic()
            bucket = self._stamps.setdefault(route_template, [])
            if min_interval > 0 and bucket:
                wait = min_interval - (now - bucket[-1])
                if wait > 0:
                    time.sleep(wait)
                    now = time.monotonic()
            window = 1.0
            bucket[:] = [stamp for stamp in bucket if now - stamp < window]
            limit = max(1, int(self.per_second))
            if len(bucket) >= limit:
                time.sleep(max(0.0, window - (now - bucket[0])))
                now = time.monotonic()
                bucket[:] = [stamp for stamp in bucket if now - stamp < window]
                if len(bucket) >= limit:
                    return False
            bucket.append(time.monotonic())
            return True

    def wait_or_raise(self, route_template: str) -> None:
        if not self.wait(route_template):
            raise local_rate_limited_error()