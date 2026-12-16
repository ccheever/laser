"""Compile directed faults together, preserving each affected call path."""
from pathlib import Path
import re

# Bodies are indented. All carrier functions and their test entry points
# have single-line headers. Never duplicate an ABI export or a constant.
FUNCTION = re.compile(r"^(?:pub )?fn (\w+)\([^\n]+\n(?:\t[^\n]*\n)+", re.M)
CALL = re.compile(r"\b(\w+)(?=\()")


def batch(code):
    functions = {m[1]: m[0] for m in FUNCTION.finditer(code)}
    calls = {name: set(CALL.findall(src)) for name, src in functions.items()}
    faults = []
    output = [code]
    for i, line in enumerate(Path("oracle/seeds.tsv").read_text().splitlines()):
        label, old, new = line.split("\t")
        assert code.count(old) == 1, label
        target, = [name for name, src in functions.items() if old in src]
        affected = {target}
        while True:
            callers = {name for name, uses in calls.items() if uses & affected}
            if callers <= affected:
                break
            affected.update(callers)
        # Unchanged helpers are shared. Every caller up to and including
        # the tests gets a private name for this one fault.
        names = {name: f"{name}_seed_{i}" for name in affected}
        witnesses = {names[name] for name in affected if name.startswith("test_")}
        assert witnesses, label
        faults.append((label, witnesses))
        for name, src in functions.items():
            if name in affected:
                output.append(CALL.sub(lambda m: names.get(m[1], m[1]), src.replace(old, new)))
    return "\n".join(output), faults


def rejected(report, faults):
    assert report["failed"] > 0 and not report["fuel_exhausted"]
    assert not report.get("entry_errors")
    if "entries" in report:
        entry, = report["entries"]
        assert entry["path"] == "seeds.lsrk" and entry["status"] == "complete"
        assert all(t["status"] in ("passed", "failed") for t in entry["tests"])
    failed = {test["test"] for test in report["failures"]}
    assert failed <= set.union(*(cases for _, cases in faults)), failed
    survivors = [label for label, cases in faults if not failed & cases]
    assert not survivors, survivors
    return [label for label, _ in faults]
