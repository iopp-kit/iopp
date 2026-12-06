from __future__ import annotations

import hmac
from datetime import UTC, datetime
from hashlib import sha256

from iopp.integration.directions.receive.verify import HmacSignatureVerifier


def sign_webhook_for_test(
    *,
    secret: str,
    body: bytes,
    tolerance_s: float = 300.0,
    timestamp: datetime | None = None,
) -> dict[str, str]:
    """Produce headers verifiable by ``HmacSignatureVerifier`` (003)."""
    when = timestamp or datetime.now(tz=UTC)
    ts = str(when.timestamp())
    payload = ts.encode("ascii") + b"." + body
    digest = hmac.new(secret.encode("utf-8"), payload, sha256).hexdigest()
    return {
        "x-timestamp": ts,
        "x-signature": digest,
        "x-delivery-id": digest[:16],
    }


def verify_signed_webhook(secret: str, headers: dict[str, str], body: bytes) -> None:
    verifier = HmacSignatureVerifier(secret=secret)
    verifier.verify(headers, body)