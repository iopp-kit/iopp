"""Rules for pytest test function names (easy-backend / iopp architecture guards)."""

from __future__ import annotations

import ast
import re
from collections.abc import Iterable, Iterator
from dataclasses import dataclass
from pathlib import Path

# At least three segments after test_: test_<unit>_<condition>_<expected>
TEST_NAME_PATTERN = re.compile(r"^test_(?:[a-z0-9]+_){2,}[a-z0-9]+$")

CONDITION_INTRODUCERS = frozenset(
    {"with", "without", "when", "if", "on", "after", "before", "given"}
)

# First segment of <expected> must be one of these (verb-led outcome).
EXPECTED_VERBS = frozenset(
    {
        "accepts",
        "accept",
        "allows",
        "allow",
        "applies",
        "apply",
        "becomes",
        "become",
        "blocks",
        "block",
        "builds",
        "build",
        "calls",
        "call",
        "classifies",
        "classify",
        "clears",
        "clear",
        "collapses",
        "collapse",
        "converts",
        "convert",
        "counts",
        "count",
        "creates",
        "create",
        "decodes",
        "decode",
        "deletes",
        "delete",
        "denies",
        "deny",
        "derives",
        "derive",
        "detects",
        "detect",
        "encodes",
        "encode",
        "enforces",
        "enforce",
        "equals",
        "equal",
        "excludes",
        "exclude",
        "extracts",
        "extract",
        "fails",
        "fail",
        "falls",
        "fall",
        "fills",
        "fill",
        "flags",
        "flag",
        "grants",
        "grant",
        "guards",
        "guard",
        "handles",
        "handle",
        "has",
        "have",
        "includes",
        "include",
        "installs",
        "install",
        "invents",
        "invent",
        "joins",
        "join",
        "keeps",
        "keep",
        "links",
        "link",
        "lists",
        "list",
        "loads",
        "load",
        "maps",
        "map",
        "marks",
        "mark",
        "matches",
        "match",
        "merges",
        "merge",
        "normalizes",
        "normalize",
        "omits",
        "omit",
        "overrules",
        "overrule",
        "overwrites",
        "overwrite",
        "parses",
        "parse",
        "partitions",
        "partition",
        "passes",
        "pass",
        "persists",
        "persist",
        "projects",
        "project",
        "promotes",
        "promote",
        "raises",
        "raise",
        "reads",
        "read",
        "records",
        "record",
        "redirects",
        "redirect",
        "rejects",
        "reject",
        "refuses",
        "refuse",
        "remains",
        "remain",
        "removes",
        "remove",
        "reports",
        "report",
        "requires",
        "require",
        "resolves",
        "resolve",
        "retries",
        "retry",
        "returns",
        "return",
        "runs",
        "run",
        "schedules",
        "schedule",
        "sends",
        "send",
        "sets",
        "set",
        "skips",
        "skip",
        "sorts",
        "sort",
        "splits",
        "split",
        "stays",
        "stay",
        "stores",
        "store",
        "strips",
        "strip",
        "survives",
        "survive",
        "throttles",
        "throttle",
        "unwraps",
        "unwrap",
        "updates",
        "update",
        "uses",
        "use",
        "validates",
        "validate",
        "writes",
        "write",
        "yields",
        "yield",
        "is",
        "complies",
        "comply",
        "declares",
        "declare",
        "satisfies",
        "satisfy",
    }
)

# Kept for audit tooling and docs cross-reference.
NAME_MARKERS = EXPECTED_VERBS | CONDITION_INTRODUCERS | frozenset({"then"})

# Scan-processing unit tests: full file stem; no then; no passes / is / has as expected verb.
SCAN_PROCESSING_UNIT_SUFFIX = "tests/unit/scan_processing"
SCAN_PROCESSING_WEAK_EXPECTED = frozenset({"passes", "pass", "is", "has"})
WEAK_EXPECTED_LEAD = frozenset({"passes", "pass", "is", "has"})


def is_scan_processing_unit_path(module_path: Path) -> bool:
    norm = module_path.as_posix().replace("\\", "/")
    return f"/{SCAN_PROCESSING_UNIT_SUFFIX}/" in f"/{norm}/"


def _segments(name: str) -> list[str]:
    if not name.startswith("test_"):
        return []
    return name[5:].split("_")


def module_unit_prefix(test_module_path: Path) -> str:
    """Derive unit vocabulary from test_<topic>.py (may be multi-segment)."""
    stem = test_module_path.stem
    if stem.startswith("test_"):
        return stem[5:].lower()
    return stem.lower()


def file_unit_terms(test_module_path: Path) -> list[str]:
    return module_unit_prefix(test_module_path).split("_")


def _unit_span(parts: list[str], file_parts: list[str]) -> int | None:
    """Leading segments that are terms from the test module stem (contiguous prefix of parts)."""
    if not parts or not file_parts:
        return None
    file_terms = set(file_parts)
    k = 0
    while k < len(parts) and parts[k] in file_terms:
        k += 1
    return k if k >= 1 else None


def _expected_verb_index(remainder: list[str]) -> int | None:
    for i, seg in enumerate(remainder):
        if seg in EXPECTED_VERBS:
            return i
    return None


def _expected_outcome_ok(expected: list[str]) -> bool:
    if not expected or expected[0] not in EXPECTED_VERBS:
        return False
    if expected[0] in WEAK_EXPECTED_LEAD:
        return False
    if expected[:2] == ["returns", "ok"]:
        return False
    if len(expected) >= 2 and expected[0] == "matches" and expected[1] == "expectation":
        return False
    return True


def _split_condition_expected(remainder: list[str]) -> tuple[list[str], list[str]] | None:
    """First verb-led expected segment that is not a placeholder outcome."""
    hit: tuple[list[str], list[str]] | None = None
    for i, seg in enumerate(remainder):
        if i < 1 or seg not in EXPECTED_VERBS:
            continue
        expected = remainder[i:]
        if _expected_outcome_ok(expected):
            hit = (remainder[:i], expected)
    return hit


def parse_scan_processing_unit_name(
    name: str, module_path: Path
) -> tuple[list[str], list[str], list[str]] | None:
    """Same as parse_test_function_name, but full module stem and no weak / then segments."""
    parts = _segments(name)
    if "then" in parts:
        return None
    file_parts = file_unit_terms(module_path)
    if len(parts) <= len(file_parts) or parts[: len(file_parts)] != file_parts:
        return None
    parsed = parse_test_function_name(name, module_path)
    if parsed is None:
        return None
    unit, _condition, expected = parsed
    if unit != file_parts:
        return None
    if expected[0] in SCAN_PROCESSING_WEAK_EXPECTED:
        return None
    return parsed


def parse_test_function_name(
    name: str, module_path: Path
) -> tuple[list[str], list[str], list[str]] | None:
    """Split into unit, condition, expected; None when the name does not conform."""
    parts = _segments(name)
    if not TEST_NAME_PATTERN.match(name):
        return None
    file_parts = file_unit_terms(module_path)
    unit_len = _unit_span(parts, file_parts)
    if unit_len is None:
        return None
    unit = parts[:unit_len]
    remainder = parts[unit_len:]
    if not remainder:
        return None
    split = _split_condition_expected(remainder)
    if split is None:
        return None
    condition, expected = split
    if not condition or not expected or len(condition) < 2:
        return None
    return unit, condition, expected


def is_valid_test_function_name(name: str, module_path: Path | None = None) -> bool:
    """True for test_<unit>_<condition>_<expected> (unit from file stem; expected verb-led)."""
    if module_path is None:
        parts = _segments(name)
        if not TEST_NAME_PATTERN.match(name) or len(parts) < 3:
            return False
        remainder = parts[1:]
        exp_i = _expected_verb_index(remainder)
        return exp_i is not None and exp_i >= 1
    if is_scan_processing_unit_path(module_path):
        return parse_scan_processing_unit_name(name, module_path) is not None
    return parse_test_function_name(name, module_path) is not None


def _infer_expected_segments(condition_body: str) -> list[str]:
    """Turn condition text into a verb-led expected tail (no placeholders)."""
    if "out_of_scope" in condition_body:
        return ["flags", "out", "of", "scope"]
    if "critical" in condition_body:
        return ["raises", "critical"]
    if "missing" in condition_body:
        return ["reports", "missing"]
    if "inconsistent" in condition_body:
        return ["flags", "inconsistent"]
    if "invalid" in condition_body:
        return ["rejects", "invalid"]
    if "forbidden" in condition_body or "denied" in condition_body:
        return ["returns", "forbidden"]
    if "empty" in condition_body:
        return ["yields", "empty"]
    if "reject" in condition_body or "refus" in condition_body:
        return ["rejects", "request"]
    if "parse" in condition_body or "parses" in condition_body:
        return ["parses", "value"]
    if "extract" in condition_body:
        return ["extracts", "fields"]
    if "decode" in condition_body or "encode" in condition_body:
        return ["decodes", "payload"]
    if "match" in condition_body or "equal" in condition_body:
        return ["matches", "expected"]
    if "list" in condition_body or "catalog" in condition_body:
        return ["lists", "items"]
    if "persist" in condition_body or "store" in condition_body:
        return ["persists", "record"]
    if "return" in condition_body:
        return ["returns", "value"]
    if "raise" in condition_body or "error" in condition_body:
        return ["raises", "error"]
    return ["reports", "result"]


def _normalize_name_parts(module_path: Path, parts: list[str]) -> list[str]:
    """Align unit prefix to file stem and drop placeholder tails."""
    file_parts = file_unit_terms(module_path)
    k = _unit_span(parts, file_parts) or 0
    rest = list(parts[k:] if k else parts)
    if k == 0 and parts[: len(file_parts)] != file_parts:
        rest = list(parts)
    while len(rest) >= 2 and rest[-2:] == ["returns", "ok"]:
        rest = rest[:-2]
    while rest and rest[-1] in ("passes", "pass"):
        rest.pop()
    if rest and rest[0] == "when":
        rest[0] = "with"
    elif rest and rest[0] not in CONDITION_INTRODUCERS:
        rest.insert(0, "with")
    if len(rest) > 2 and rest[1] == "invoked":
        rest.pop(1)
    return file_parts + rest


def build_compliant_test_name(module_path: Path, name: str) -> str | None:
    """Build test_<unit>_with_<condition>_<verb…> from any legacy name."""
    parts = _segments(name)
    if len(parts) < 2:
        return None
    merged = _normalize_name_parts(module_path, parts)
    file_parts = file_unit_terms(module_path)
    if merged[: len(file_parts)] != file_parts:
        merged = file_parts + merged[len(file_parts) :]
    rest = merged[len(file_parts) :]
    if not rest:
        rest = ["with", "default", "case"]
    strong = [
        i
        for i, seg in enumerate(rest)
        if i >= 2 and seg in EXPECTED_VERBS and _expected_outcome_ok(rest[i:])
    ]
    if strong:
        candidate = f"test_{'_'.join(merged)}"
        if TEST_NAME_PATTERN.match(candidate) and is_valid_test_function_name(
            candidate, module_path=module_path
        ):
            return candidate
    cond_body = "_".join(rest[1:]) if rest[0] in CONDITION_INTRODUCERS else "_".join(rest)
    expected = _infer_expected_segments(cond_body)
    intro = rest[0] if rest and rest[0] in CONDITION_INTRODUCERS else "with"
    condition = rest[1:] if rest and rest[0] in CONDITION_INTRODUCERS else rest
    if not condition:
        condition = ["default", "case"]
    candidate = f"test_{'_'.join(file_parts + [intro, *condition, *expected])}"
    if not TEST_NAME_PATTERN.match(candidate):
        return None
    if is_valid_test_function_name(candidate, module_path=module_path):
        return candidate
    shorter = condition[:]
    while shorter and shorter[-1] == expected[0]:
        shorter.pop()
    if not shorter:
        shorter = ["default", "case"]
    candidate2 = f"test_{'_'.join(file_parts + [intro, *shorter, *expected])}"
    if TEST_NAME_PATTERN.match(candidate2) and is_valid_test_function_name(
        candidate2, module_path=module_path
    ):
        return candidate2
    return None


def strip_then_from_test_name(name: str, module_path: Path) -> str | None:
    """Remove ``then`` segments; keep full file stem. None if already free of then."""
    parts = _segments(name)
    if "then" not in parts:
        return None
    file_parts = file_unit_terms(module_path)
    without = [p for p in parts if p != "then"]
    if without[: len(file_parts)] != file_parts:
        without = file_parts + [p for p in parts[len(file_parts) :] if p != "then"]
    candidate = f"test_{'_'.join(without)}"
    return candidate if TEST_NAME_PATTERN.match(candidate) else None


def suggest_scan_processing_unit_name(test_module_path: Path, name: str) -> str | None:
    """Rename scan-processing unit tests (full stem, no placeholders)."""
    stripped = strip_then_from_test_name(name, test_module_path)
    if stripped:
        built = build_compliant_test_name(test_module_path, stripped)
        if built:
            return built
    return build_compliant_test_name(test_module_path, name)


def suggest_compliant_name(test_module_path: Path, name: str) -> str | None:
    """Propose a compliant rename; None if already valid."""
    if is_valid_test_function_name(name, module_path=test_module_path):
        return None
    built = build_compliant_test_name(test_module_path, name)
    if built:
        return built
    if is_scan_processing_unit_path(test_module_path):
        return suggest_scan_processing_unit_name(test_module_path, name)
    unit = module_unit_prefix(test_module_path)
    file_parts = file_unit_terms(test_module_path)
    parts = _segments(name)
    if len(parts) < 2:
        return None

    k = _unit_span(parts, file_parts) or 0
    tail_parts = list(parts[k:] if k else parts)
    while tail_parts and tail_parts[-1] in ("passes", "pass"):
        tail_parts.pop()

    if not tail_parts:
        tail_parts = ["default", "case"]

    remainder: list[str] = []
    if tail_parts[0] not in CONDITION_INTRODUCERS:
        remainder.append("with")
    remainder.extend(tail_parts)

    strong = [
        i
        for i, seg in enumerate(remainder)
        if seg in EXPECTED_VERBS and _expected_outcome_ok(remainder[i:])
    ]
    if not strong:
        body = "_".join(remainder[1:])
        remainder.extend(_infer_expected_segments(body))
    else:
        exp_i = strong[-1]
        if exp_i < 2:
            body = "_".join(remainder[1:exp_i] + remainder[exp_i + 1 :])
            remainder = remainder[:exp_i] + _infer_expected_segments(body or "default_case")

    if _split_condition_expected(remainder) is None:
        body = "_".join(remainder[1:])
        remainder.extend(_infer_expected_segments(body))

    candidate = f"test_{unit}_{'_'.join(remainder)}"
    if is_valid_test_function_name(candidate, module_path=test_module_path):
        return candidate

    return candidate if TEST_NAME_PATTERN.match(candidate) else None


@dataclass(frozen=True, slots=True)
class TestFunctionRef:
    path: Path
    lineno: int
    name: str


def _parametrize_calls(func: ast.FunctionDef) -> list[ast.Call]:
    calls: list[ast.Call] = []
    for dec in func.decorator_list:
        if isinstance(dec, ast.Call):
            func_node = dec.func
            if isinstance(func_node, ast.Attribute) and func_node.attr == "parametrize":
                calls.append(dec)
            elif isinstance(func_node, ast.Name) and func_node.id == "parametrize":
                calls.append(dec)
    return calls


def parametrize_missing_ids(func: ast.FunctionDef) -> bool:
    """True when any pytest.mark.parametrize on func lacks an explicit ids= argument."""
    for call in _parametrize_calls(func):
        if not any(kw.arg == "ids" for kw in call.keywords if kw.arg):
            return True
    return False


def iter_test_functions(paths: Iterable[Path]) -> Iterator[TestFunctionRef]:
    """Yield module-level test functions from each test_*.py file."""
    for path in sorted(paths):
        if not path.name.startswith("test_") or path.suffix != ".py":
            continue
        try:
            tree = ast.parse(path.read_text(encoding="utf-8", errors="replace"), filename=str(path))
        except SyntaxError:
            continue
        for node in tree.body:
            if isinstance(node, ast.FunctionDef) and node.name.startswith("test_"):
                yield TestFunctionRef(path=path, lineno=node.lineno, name=node.name)


def collect_name_violations(roots: Iterable[Path]) -> list[TestFunctionRef]:
    files: list[Path] = []
    for root in roots:
        if root.is_file():
            files.append(root)
        else:
            files.extend(root.rglob("test_*.py"))
    return [
        ref
        for ref in iter_test_functions(files)
        if not is_valid_test_function_name(ref.name, module_path=ref.path)
    ]


def collect_parametrize_violations(roots: Iterable[Path]) -> list[tuple[Path, int, str]]:
    hits: list[tuple[Path, int, str]] = []
    files: list[Path] = []
    for root in roots:
        if root.is_file():
            files.append(root)
        else:
            files.extend(root.rglob("test_*.py"))
    for path in sorted(files):
        if not path.name.startswith("test_") or path.suffix != ".py":
            continue
        try:
            tree = ast.parse(path.read_text(encoding="utf-8", errors="replace"), filename=str(path))
        except SyntaxError:
            continue
        for node in tree.body:
            if isinstance(node, ast.FunctionDef) and node.name.startswith("test_"):
                if parametrize_missing_ids(node):
                    hits.append((path, node.lineno, node.name))
    return hits