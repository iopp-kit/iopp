from __future__ import annotations


class CrosswalkStorageError(Exception):
    """Persistence failure when resolving or linking IDs (distinct from ``NotFound`` outcomes)."""