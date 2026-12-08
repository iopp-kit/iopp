"""Inbound | Outbound & Pull | Push — shared integration kit."""

from iopp._facade import FACADE_PUBLIC_NAMES, install_kit_public_facades

__version__ = "0.1.0"

install_kit_public_facades()

__all__ = ["__version__", *FACADE_PUBLIC_NAMES]