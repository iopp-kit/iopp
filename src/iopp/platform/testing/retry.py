from __future__ import annotations

import contextlib
from collections.abc import Iterator

from iopp.transport.retry import enable_fast_retry_mode, reset_fast_retry_mode


@contextlib.contextmanager
def enable_fast_retries() -> Iterator[None]:
    """Disable retry delays while preserving retry attempt and budget logic."""
    token = enable_fast_retry_mode()
    try:
        yield
    finally:
        reset_fast_retry_mode(token)