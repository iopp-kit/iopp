from __future__ import annotations

import pytest

from iopp.receive.verify import VerificationError, verify_shared_secret


def test_shared_secret_when_mismatch_raises_verification_error() -> None:
    with pytest.raises(VerificationError):
        verify_shared_secret("wrong", "expected")


def test_shared_secret_when_match_accepts() -> None:
    verify_shared_secret("s3cr3t", "s3cr3t")