"""Keep every vector and private test that transitively uses a changed declaration."""
import os
from pathlib import Path
import re
from mutations import select, source


def units(text):
    return {m[1]: m[0] for m in re.finditer(
        r"^(?:pub )?(?:fn|record|sum|const) (\w+).*?(?=^(?:pub )?(?:fn|record|sum|const) |\Z)",
        text, re.S | re.M)}


def references(text):
    plain = re.sub(r'b"(?:[^"\\]|\\.)*"|//[^\n]*', '', text)
    return set(re.findall(r'\b\w+\b', plain))


original = units(Path(os.environ["TREE_ORIGINAL"]).read_text())
trial = units(Path(os.environ["TREE_SUBJECT"]).read_text())
assert original.keys() == trial.keys()
affected = {n for n in original if original[n] != trial[n]}
assert len(affected) <= 1
if not affected:
    # Always exercise the entire unmodified suite for the baseline.
    Path("trial.lsrk").write_text(source)
else:
    graph = {name: references(unit) for name, unit in units(source).items()}
    while True:
        callers = {n for n, calls in graph.items() if calls & affected}
        if callers <= affected:
            break
        affected |= callers
    prefix = "test_cs_tree_"
    tests = sorted(n[len(prefix):] for n in affected if n.startswith(prefix))
    assert tests
    # A generated function packs independent assertions with no shared state.
    lines = (line for line in source.splitlines(keepends=True)
             if not line.startswith("  if not (") or references(line) & affected)
    code = select("".join(lines), "(?:" + "|".join(tests) + ")$")
    assert "pub fn test_cs_tree_" in code
    Path("trial.lsrk").write_text(code)
