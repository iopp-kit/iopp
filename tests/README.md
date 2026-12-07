# iopp tests

Run from `packages/iopp/`:

```bash
pytest -q
pytest tests/unit -q
pytest tests/integration -q
pytest tests/architecture -q
```

Configuration: [`pyproject.toml`](../pyproject.toml) (`testpaths = ["tests"]`).

## Layout

```text
tests/
├── naming_rules.py      # pytest function name parser and enforcement helpers
├── unit/                # small tests (no network in default CI)
├── integration/         # medium tests (DB, async flows)
├── contract/            # fixture walks and consumer contracts
├── architecture/        # import boundaries and repo-wide guards (incl. test naming)
└── scaffold/            # copier output regression tests
```

## File and function naming

Keep the `test_<topic>.py` **file** convention at any depth; pytest discovers all modules under `tests/`.

**Function names** must follow `test_<unit>_<condition>_<expected>`:

- `<unit>` segments must be terms from the module stem (`test_<topic>.py`).
- `<condition>` is at least one segment before `<expected>`; prefer introducers such as `with`, `when`, `without`, `if`, `on`, `after`, `before`, `given`.
- `<expected>` starts with a verb (`returns`, `raises`, `lists`, `extracts`, … — see `EXPECTED_VERBS` in [`naming_rules.py`](naming_rules.py)).

Parametrized tests must declare `ids=` on `@pytest.mark.parametrize`.

## Enforcement

| Layer | What runs |
| --- | --- |
| **Every pytest session** | [`conftest.py`](conftest.py) `pytest_sessionstart` scans all of `tests/` (override with `--no-naming-guard` for local debugging only). |
| **Architecture tests** | [`architecture/test_test_function_naming.py`](architecture/test_test_function_naming.py) (parser regression + same scan). |
| **Import / lint gate** | [`architecture/test_import_contracts.py`](architecture/test_import_contracts.py) runs `scripts/audit_test_function_names.py`. |
| **CI** | [`.github/workflows/ci.yml`](../.github/workflows/ci.yml) in each package repo; local mirror: [`python tools/ci_local.py`](../../../tools/ci_local.py) / [`compose.test.yml`](../../../compose.test.yml). |

Audit: `python scripts/audit_test_function_names.py tests`.  
List violations: `python scripts/list_test_naming_violations.py tests`.  
Bulk fix: `python scripts/fix_test_function_names.py tests`.

Aligned with easy-backend `tests/naming_rules.py` (reference implementation under `easy/backend/tests/`).