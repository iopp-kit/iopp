from __future__ import annotations

from pathlib import Path

_ALLOWED_TOP_LEVEL = frozenset(
    {
        "__init__.py",
        "_persistence.py",
        "_facade.py",
        "transport",
        "integration",
        "platform",
    }
)

_INTEGRATION_CHILDREN = frozenset({"governance", "replication", "directions"})

_GOVERNANCE_CHILDREN = frozenset({"base", "runtime", "peers"})

_BASE_CHILDREN = frozenset({"models"})

_RUNTIME_CHILDREN = frozenset({"lifecycle", "policy"})

_PEERS_CHILDREN = frozenset({"crosswalk", "migration", "history"})

_REPLICATION_CHILDREN = frozenset({"state", "ports"})

_DIRECTIONS_CHILDREN = frozenset({"receive", "serve"})

_LEGACY_FACADE_DIRS = frozenset(
    {
        "models",
        "state",
        "lifecycle",
        "policy",
        "crosswalk",
        "migration",
        "history",
        "receive",
        "ports",
        "serve",
        "observability",
        "testing",
    }
)


def _child_dirs(path: Path) -> set[str]:
    return {
        p.name
        for p in path.iterdir()
        if p.is_dir() and p.name != "__pycache__" and not p.name.startswith(".")
    }


def test_kit_top_level_modules_with_transport_integration_platform_match_contract() -> None:
    root = Path(__file__).resolve().parents[2] / "src" / "iopp"
    for child in root.iterdir():
        if child.name.startswith(".") or child.name == "__pycache__":
            continue
        if child.is_file() and child.suffix != ".py":
            continue
        name = child.name if child.is_dir() else child.name
        assert name in _ALLOWED_TOP_LEVEL, f"unexpected top-level kit module: {name}"
    assert not (root / "layers").exists(), "remove layers/; use transport/, integration/, platform/"
    assert not (root / "provider").is_dir(), "rename provider/ to integration/"


def test_kit_integration_tree_with_governance_replication_directions_match_contract() -> None:
    integration = Path(__file__).resolve().parents[2] / "src" / "iopp" / "integration"
    assert _child_dirs(integration) == _INTEGRATION_CHILDREN

    governance = integration / "governance"
    assert _child_dirs(governance) == _GOVERNANCE_CHILDREN
    assert _child_dirs(governance / "base") == _BASE_CHILDREN
    assert _child_dirs(governance / "runtime") == _RUNTIME_CHILDREN
    assert _child_dirs(governance / "peers") == _PEERS_CHILDREN

    assert _child_dirs(integration / "replication") == _REPLICATION_CHILDREN
    assert _child_dirs(integration / "directions") == _DIRECTIONS_CHILDREN


def test_kit_platform_tree_with_observability_and_testing_match_contract() -> None:
    platform = Path(__file__).resolve().parents[2] / "src" / "iopp" / "platform"
    assert _child_dirs(platform) == frozenset({"observability", "testing"})


def test_kit_top_level_with_legacy_facade_dirs_rejects_layout() -> None:
    root = Path(__file__).resolve().parents[2] / "src" / "iopp"
    for name in _LEGACY_FACADE_DIRS:
        assert not (root / name).is_dir(), (
            f"remove legacy facade dir {name}/; public exports live in iopp/__init__.py"
        )