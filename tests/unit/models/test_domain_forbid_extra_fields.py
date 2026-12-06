from __future__ import annotations

import pytest
from pydantic import ValidationError

from iopp.models import DomainModel


class InternalRecord(DomainModel):
    id: str


def test_domain_forbid_extra_fields_with_extra_property_rejects_record() -> None:
    with pytest.raises(ValidationError):
        InternalRecord.model_validate({"id": "1", "surprise": True})