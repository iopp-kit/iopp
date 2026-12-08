"""Wire public ``iopp.<module>`` packages to implementation modules under ``iopp``."""

from __future__ import annotations

import importlib
import pkgutil
import sys
from types import ModuleType

FACADE_PUBLIC_NAMES: tuple[str, ...] = ()


def _wire(public: str, impl: ModuleType) -> None:
    public_root = f"iopp.{public}"
    impl_root = impl.__name__
    if public_root == impl_root:
        return
    paths = getattr(impl, "__path__", None)
    if paths is None:
        sys.modules[public_root] = impl
        return
    for _finder, name, _ispkg in pkgutil.walk_packages(paths, prefix=f"{impl_root}."):
        alias = name.replace(impl_root, public_root, 1)
        if alias not in sys.modules:
            sys.modules[alias] = importlib.import_module(name)
    sys.modules.setdefault(public_root, impl)


def install_kit_public_facades() -> None:
    global FACADE_PUBLIC_NAMES

    from iopp.integration import client
    from iopp.integration.directions import receive, serve
    from iopp.integration.governance.base import models
    from iopp.integration.governance.peers import crosswalk, history, migration
    from iopp.integration.governance.runtime import lifecycle, policy
    from iopp.integration.replication import ports, state
    from iopp.platform import observability, testing

    bindings = (
        ("client", client),
        ("models", models),
        ("state", state),
        ("lifecycle", lifecycle),
        ("policy", policy),
        ("crosswalk", crosswalk),
        ("migration", migration),
        ("history", history),
        ("receive", receive),
        ("ports", ports),
        ("serve", serve),
        ("observability", observability),
        ("testing", testing),
    )
    for name, module in bindings:
        _wire(name, module)
    FACADE_PUBLIC_NAMES = tuple(name for name, _ in bindings)