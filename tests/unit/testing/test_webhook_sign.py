from __future__ import annotations

from iopp.testing.webhooks import sign_webhook_for_test, verify_signed_webhook


def test_webhook_sign_with_signed_body_accepts_verification() -> None:
    secret = "test-secret"
    body = b'{"event":"created"}'
    headers = sign_webhook_for_test(secret=secret, body=body)
    verify_signed_webhook(secret, headers, body)