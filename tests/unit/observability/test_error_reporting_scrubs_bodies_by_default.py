from __future__ import annotations

from iopp.observability.redaction import RedactionPolicy, redact_event_dict


def test_error_reporting_scrubs_bodies_by_default_with_body_key_omits_payload() -> None:
    redacted = redact_event_dict(
        {"body": '{"secret": true}', "error_class": "MappingError"},
        RedactionPolicy(),
    )

    assert "body" not in redacted
    assert redacted["error_class"] == "MappingError"