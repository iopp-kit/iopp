from __future__ import annotations

import os
import subprocess
import sys
from pathlib import Path

from conftest import install_generated


def test_ownership_policy_validation_with_invalid_policy_fails_fast(scaffold_tmp: Path) -> None:
    install_generated(scaffold_tmp)
    env = os.environ.copy()
    env["PYTHONPATH"] = str(scaffold_tmp.parent) + os.pathsep + env.get("PYTHONPATH", "")
    policy = scaffold_tmp / "domain/policy/ownership.yaml"
    policy.write_text(
        "default:\n"
        "  ops: [read]\n"
        "models:\n"
        "  sample:\n"
        "    ops: [read, create, update]\n"
        "    delete_mode: archive\n"
        "    fields:\n"
        "      name:\n"
        "        owner: maybe\n"
        "        direction: both\n",
        encoding="utf-8",
    )
    result = subprocess.run(
        [
            sys.executable,
            "-c",
            "from scaffoldtest_integration.domain.policy.loader import load_ownership_policy; "
            "load_ownership_policy()",
        ],
        cwd=scaffold_tmp,
        env=env,
    )
    assert result.returncode != 0


def test_ownership_policy_validation_with_valid_policy_loads(scaffold_tmp: Path) -> None:
    install_generated(scaffold_tmp)
    env = os.environ.copy()
    env["PYTHONPATH"] = str(scaffold_tmp.parent) + os.pathsep + env.get("PYTHONPATH", "")
    subprocess.run(
        [
            sys.executable,
            "-c",
            "from scaffoldtest_integration.domain.policy.loader import load_ownership_policy; "
            "p=load_ownership_policy(); assert 'sample' in p.models",
        ],
        cwd=scaffold_tmp,
        env=env,
        check=True,
    )
