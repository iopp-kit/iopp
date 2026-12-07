from __future__ import annotations

import os
from pathlib import Path


def persistence_test_url(tmp_path: Path, filename: str) -> str:
    """Return a SQLAlchemy URL for integration tests.

    Uses PostgreSQL when CI sets ``POSTGRES_DB``; otherwise a per-test SQLite file.
    """
    if os.environ.get("POSTGRES_DB"):
        user = os.environ["POSTGRES_USER"]
        password = os.environ["POSTGRES_PASSWORD"]
        host = os.environ.get("POSTGRES_HOST", "localhost")
        port = os.environ.get("POSTGRES_PORT", "5432")
        db = os.environ["POSTGRES_DB"]
        return f"postgresql+psycopg://{user}:{password}@{host}:{port}/{db}"
    safe_name = filename.removesuffix(".db")
    return f"sqlite:///{tmp_path / f'{safe_name}.db'}"