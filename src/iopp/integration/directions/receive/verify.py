from __future__ import annotations

import hmac
from dataclasses import dataclass
from datetime import UTC, datetime, timedelta
from hashlib import sha256
from typing import Protocol


class VerificationError(Exception):
    def __init__(self, message: str, *, status_code: int) -> None:
        super().__init__(message)
        self.status_code = status_code


class SignatureVerifier(Protocol):
    def verify(self, headers: dict[str, str], body: bytes) -> None: ...


@dataclass(slots=True, frozen=True)
class HmacSignatureVerifier:
    secret: str
    max_age: timedelta = timedelta(minutes=5)
    signature_header: str = "x-signature"
    timestamp_header: str = "x-timestamp"

    def verify(self, headers: dict[str, str], body: bytes) -> None:
        timestamp = headers.get(self.timestamp_header)
        signature = headers.get(self.signature_header)
        if not timestamp or not signature:
            raise VerificationError("Missing webhook signature", status_code=401)

        try:
            sent_at = datetime.fromtimestamp(float(timestamp), tz=UTC)
        except ValueError as error:
            raise VerificationError("Invalid webhook timestamp", status_code=400) from error

        age = datetime.now(tz=UTC) - sent_at
        if age > self.max_age:
            raise VerificationError("Webhook timestamp is stale", status_code=400)

        payload = timestamp.encode("ascii") + b"." + body
        expected = hmac.new(self.secret.encode("utf-8"), payload, sha256).hexdigest()
        if not hmac.compare_digest(expected, signature):
            raise VerificationError("Webhook signature mismatch", status_code=401)
