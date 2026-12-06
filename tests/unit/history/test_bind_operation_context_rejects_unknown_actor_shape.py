from __future__ import annotations

import pytest
from iopp.history.context import ActorValidationError, operation_scope


def test_bind_operation_context_with_unknown_actor_shape_raises_error() -> None:
    with pytest.raises(ActorValidationError):
        with operation_scope(
            provider="acme",
            direction="push",
            operation="history.capture",
            actor="person:42",
            correlation_id="corr-404",
        ):
            pass
