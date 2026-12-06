from __future__ import annotations

import hmac
from hashlib import sha256


def sign_webhook(secret: str, body: bytes, timestamp: str) -> str:
    payload = timestamp.encode("ascii") + b"." + body
    return hmac.new(secret.encode("utf-8"), payload, sha256).hexdigest()