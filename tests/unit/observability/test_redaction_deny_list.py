from __future__ import annotations

from iopp.observability.redaction import RedactionPolicy, redact_event_dict


def test_redaction_deny_list_with_password_key_omits_field() -> None:
    policy = RedactionPolicy()
    redacted = redact_event_dict({"password": "secret", "provider": "acme"}, policy)

    assert "password" not in redacted
    assert redacted["provider"] == "acme"