"""List test function names and parametrize decorators that fail naming rules."""

from __future__ import annotations

import sys
from pathlib import Path

_ROOT = Path(__file__).resolve().parents[1]
if str(_ROOT) not in sys.path:
    sys.path.insert(0, str(_ROOT))

from tests.naming_rules import collect_name_violations, collect_parametrize_violations  # noqa: E402


def main() -> int:
    roots = [Path(a) for a in sys.argv[1:]] if len(sys.argv) > 1 else [_ROOT / "tests"]
    names = collect_name_violations(roots)
    params = collect_parametrize_violations(roots)
    print(f"name violations: {len(names)}")
    for ref in names:
        rel = ref.path
        try:
            rel = ref.path.relative_to(_ROOT)
        except ValueError:
            pass
        print(f"  {rel}:{ref.lineno}:{ref.name}")
    print(f"parametrize missing ids: {len(params)}")
    for path, lineno, name in params:
        try:
            rel = path.relative_to(_ROOT)
        except ValueError:
            rel = path
        print(f"  {rel}:{lineno}:{name}")
    return 1 if names or params else 0


if __name__ == "__main__":
    raise SystemExit(main())