from __future__ import annotations

from pathlib import Path

import yaml
from pydantic import ValidationError

from iopp.integration.governance.runtime.policy.models import ProviderPolicy


def load_policy(path: str | Path) -> ProviderPolicy:
    policy_path = Path(path)
    if not policy_path.is_file():
        raise FileNotFoundError(f"Ownership policy not found: {policy_path}")

    raw = yaml.safe_load(policy_path.read_text(encoding="utf-8"))
    if raw is None:
        raise ValueError(f"Ownership policy at {policy_path} is empty")
    if not isinstance(raw, dict):
        raise ValueError(f"Ownership policy at {policy_path} must be a mapping")

    try:
        return ProviderPolicy.model_validate(raw)
    except ValidationError as exc:
        raise ValueError(f"Invalid ownership policy at {policy_path}: {exc}") from exc


def load_ownership_policy(path: str | Path | None = None) -> ProviderPolicy:
    policy_path = Path(path) if path is not None else Path(__file__).with_name("ownership.yaml")
    return load_policy(policy_path)
