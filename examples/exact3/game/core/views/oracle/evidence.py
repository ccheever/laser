"""Write the receipt only after every requested gate has succeeded."""
import collections
import csv
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import subprocess

root = Path(os.environ["VIEWS"])


def verified(target):
    x = json.loads(Path(target + ".json").read_text())
    assert x["ok"] and x["lean_certify_ok"] and x["verification_mode"] == "lean4"
    approved = x["lean_approved_sites"]
    return dict(approved=approved, residual=x["lean_total_sites"] - approved)


def pin(name):
    p = Path(os.environ.get("KPORT", ".")) / (name + "-pin")
    if p.exists():
        return p.read_text().strip()
    return os.environ[name.upper() + "_PIN"]


def cargo(package):
    log = Path(package + ".log").read_text()
    results = re.findall(r"^test result: ok\. (\d+) passed; 0 failed; (\d+) ignored; "
                         r"0 measured; 0 filtered out;", log, re.M)
    assert results and len(results) == log.count("test result:") and "FAILED" not in log
    passed, ignored = (sum(map(int, col)) for col in zip(*results))
    assert passed > 0
    return dict(command="cargo test --offline --locked -p " + package,
                suites=len(results), passed=passed, ignored=ignored)


def case_counts():
    log = Path("exact-game-core.log").read_text()
    classes = ("sim::present_reset", "sim::present_transaction", "view::tests",
               "lens_validation", "render", "rig::taped", "rig::untaped",
               "rig_fixes::taped", "rig_fixes::untaped", "view_machine", "view_resize")
    result = {}
    for module in classes:
        cases = re.findall(r"^test " + module + r"::(.*) \.\.\. (.*)$", log, re.M)
        assert cases and all(end == "ok" for name, end in cases), module
        result[module] = len(cases)
    return result


vectors = Path("vectors").read_bytes()
assert vectors == (root / "oracle/vectors").read_bytes()
by_kind = collections.Counter(line.split()[0] for line in vectors.decode().splitlines())
tests = Path("tests.lsrk").read_text()
match = re.search(r"(\d+)/(\d+) passed .*Native -O3 == ASan/UBSan == Pilot",
                  Path("tests.log").read_text())
assert match and match[1] == match[2]
total = tests.count("pub fn test_gc_views_")
faults = tests.count("pub fn test_gc_views_refuse_")
assert total == int(match[1]) == int(Path("wasm.log").read_text().split()[0])
assert faults and total > faults

with (root / "coverage.csv").open() as f:
    files = list(csv.DictReader(f))
data = dict(
    compiler=pin("compiler"), rust=pin("exact3"), host=platform.platform(),
    rustc=subprocess.check_output(["rustc", "--version"], text=True).strip(),
    binary_sha256=hashlib.sha256(Path(os.environ["LASER"]).read_bytes()).hexdigest(),
    archive_sha256=hashlib.sha256(Path("libviews.a").read_bytes()).hexdigest(),
    joined_sha256=hashlib.sha256(Path("views.lsrk").read_bytes()).hexdigest(),
    rung1=dict(command="laser verify views.lsrk --lean --target=TARGET --json + laser build views.lsrk --lean --release --target=TARGET",
               native64=verified("native64"), wasm32=verified("wasm32")),
    rung2=dict(command="cargo build --offline --locked --release -p exact-game-core, record, cmp, laser test tests.lsrk, laser build replay.lsrk --lean --release --target=wasm32, node oracle/wasm.mjs",
               vectors=sum(by_kind.values()), kinds=dict(sorted(by_kind.items())),
               vector_sha256=hashlib.sha256(vectors).hexdigest(),
               native_sanitized_pilot=total, wasm32=total, mutations_refused=faults,
               regular_tests=total-faults),
    rung3=dict(core=cargo("exact-game-core"), dependent=cargo("exact-game-camera"),
               cases_by_module=case_counts(),
               bun=Path("bun-version").read_text().strip(),
               files=[f["rust_path"] for f in files if f["rung"] == "3"]))
(root / "evidence.json").write_text(json.dumps(data, indent=2) + "\n")
