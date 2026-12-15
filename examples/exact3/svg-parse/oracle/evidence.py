"""Emit an evidence record only after check.sh completed every command."""
from pathlib import Path
import csv
import hashlib
import json
import os
import platform
import re
import sys

d = Path(os.environ["D"])
pin = os.environ["SVG_PIN"]
assert re.fullmatch("[a-f0-9]{40}", pin)
log = (d / "svg.log").read_text()
linked = "Wasm32 link and replay unavailable (missing wasm-ld)" not in log
proofs = {}
for module in ("schema", "svg"):
    proofs[module] = {}
    for target in ("native64", "wasm32"):
        result = (d / f"{module}-{target}.log").read_text()
        assert "PROVED (" in result
        match = re.search(r"(\d+)/(\d+) sites Lean-certified", result)
        approved, total = map(int, match.groups())
        proofs[module][target] = dict(approved=approved, residual=total-approved, total=total)
    if linked:
        assert f"built {module} (wasm32" in log
    assert f"built {module} (-O3" in log

parity = re.findall(r"3-arm parity test [^\n]+?: (\d+)/(\d+) passed", log)
assert len(parity) == 2 and all(a == b for a,b in parity)
vectors, harvested = map(int, re.search(
    r"(\d+) vectors, (\d+) harvested", (d / "reference.log").read_text()).groups())
assert int(parity[1][0]) == vectors + 2 and parity[0][0] == "1"
wasm = None
wasm_commands = []
if linked:
    wasm = int(re.search(r"(\d+) Wasm32 tests passed", log)[1])
    assert wasm == int(parity[1][0])
    wasm_commands = ["node oracle/generate.mjs", "cmp generated.lsrk $D/generated.lsrk",
                     f"node oracle/wasm.mjs {wasm}"]
assert "620 variants and 44 roles match Rust generation on native64" in log
mutants = (d / "mutations.log").read_text()
killed = re.findall(r"^(\d+) (\w+) \d+\s+FAIL test_svg_", mutants, re.M)
seeds = Path("oracle/mutations.txt").read_text().splitlines()
assert [name for _, name in killed] == [s.split("|")[0] for s in seeds]
assert "all mutations rejected" in mutants

def cargo(name):
    result = (d / name).read_text()
    counts = {"exact-svg-parse": 0, "exact-kernel-style": 0}
    package = None
    for line in result.splitlines():
        if "Running " in line:
            package = next(k for k in counts if k in line or k.replace("-","_") in line)
        if line.startswith("test result: "):
            count = int(re.search(r"ok\. (\d+) passed; 0 failed; 0 ignored;", line)[1])
            if count:
                counts[package] += count
    return counts

stock = cargo("stock.log")
integrated = cargo("integration.log")
assert stock["exact-svg-parse"] == integrated["exact-svg-parse"] == 5
assert integrated["exact-kernel-style"] == 153
coverage = list(csv.DictReader(Path("coverage.csv").read_text().splitlines()))
assert len(coverage) == 8
rust = Path(os.environ["R"])
for row in coverage:
    source = rust / row["rust_path"]
    assert source.read_bytes().count(b"\n") == int(row["rust_lines"])
    if source.name == "path.rs":
        assert (row["status"],row["rung"]) == ("partial","1")
    else:
        assert row["rung"] == "3"

arc_log = (d / "arcs.log").read_text()
arc_status = int(sys.argv[1])
counts, coordinates = map(int,re.search(
    r"audit arcs: (\d+) count, (\d+) coordinate differences", arc_log).groups())
failures = [line.split(" K [")[0] for line in arc_log.splitlines() if line.startswith("FAIL arc ")]
assert len(failures) == counts + coordinates
assert arc_status == int(bool(failures))
reference = (d / "rust-arcs.txt").read_text().splitlines()
linux = Path("oracle/linux-x86_64.txt").read_text().splitlines()
inputs = Path("oracle/arcs.txt").read_text().splitlines()
assert len(inputs) == len(reference) == len(linux) == 3
assert all(line.startswith(text+" [") for line,text in zip(reference,inputs))

adapter_log = (d / "integration.log").read_text()
assert "14641 caller-built bounds and 1936 viewport mappings matched" in adapter_log
count_cases, coordinate_cases = map(int,re.search(
    r"1000000 adapted arcs: (\d+) count, (\d+) coordinate differences", adapter_log).groups())
adapter_status = int((d / "adapter-check.status").read_text())
assert adapter_status == int(count_cases + coordinate_cases > 0)

evidence = {
    "crate": "exact-svg-parse",
    "passed": arc_status == adapter_status == 0,
    "adapter_differential": {
        "command": "$D/adapter_check", "exit": adapter_status,
        "bounds_passed": 14641, "viewport_passed": 1936,
        "arcs": 1000000, "segment_count_differences": count_cases,
        "coordinate_only_differences": coordinate_cases,
    },
    "arc_differential": {
        "command": "$D/arcs", "exit": arc_status, "inputs": len(inputs),
        "segment_count_differences": counts, "coordinate_only_differences": coordinates,
        "failures": failures,
        "rust_differences_from_linux_x86_64": sum(a != b for a,b in zip(linux,reference)),
    },
    "rust_pin": "fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f",
    "compiler_pin": pin,
    "vendor_revision": Path("vendor/revision").read_text().strip(),
    "host": {"os": platform.platform(), "arch": platform.machine(), "node": platform.node()},
    "command": "./check.sh",
    "wasm32_link": "passed" if linked else "missing wasm-ld",
    "files": {r["rust_path"]: {"status": r["status"], "rung": int(r["rung"])} for r in coverage},
    "rungs": {
        "1": {
            "commands": ["bash oracle/run.sh",
                         "laser verify $D/{schema,svg}.lsrk --lean --target={native64,wasm32}",
                         "./join.sh >$D/svg.lsrk",
                         "laser build $D/{schema,svg}.lsrk --release --lean --target=native64",
                         *(["laser build $D/{schema,svg,replay}.lsrk --release --lean --target=wasm32"] if linked else [])],
            "lean_sites": proofs,
            "wasm_bytes": {m: (d / f"{m}.wasm").stat().st_size for m in proofs if linked},
        },
        "2": {
            "commands": ["cargo test --offline --locked --release -p exact-svg-parse",
                         "bash oracle/reference.sh", "bash oracle/run.sh",
                         "laser test $D/schema_test.lsrk --target=native64",
                         "laser test $D/replay.lsrk --target=native64",
                         "$D/constants", *wasm_commands,
                         "$D/schema <generated.rs>", "$D/check", "python3 oracle/mutate.py"],
            "stock_tests": stock["exact-svg-parse"],
            "rust_test_text_inputs": harvested, "rust_vectors": vectors,
            "schema_vectors": 1, "k_only_tests": 2,
            "three_arm_passed": sum(int(a) for a,b in parity),
            "wasm_replay_passed": wasm, "wasm_schema_generations": int(linked),
            "wasm_schema_refusals": 2 if linked else 0,
            "native_schema_refusals": 2, "adapter_constants": 3,
            "vector_sha256": {s: hashlib.sha256((d/f"{s}.lsrk").read_bytes()).hexdigest()
                              for s in ("vectors","schema_vector")},
            "native_differential": [x for x in log.splitlines() if re.match(r"^\d+ ", x) and "Wasm32" not in x],
            "mutations_refused": len(killed), "mutation_labels": [s for _,s in killed],
        },
        "3": {
            "commands": ["bash oracle/integrate.sh", "python3 oracle/adapter/overlay.py",
                         "cargo test --locked --offline --release --no-fail-fast -p exact-svg-parse -p exact-kernel-style"],
            "passed": integrated, "failed": 0, "ignored": 0,
        },
    },
}
Path("evidence.json").write_text(json.dumps(evidence, indent=2)+"\n")
print("Integrated tests", integrated, "Audit arc failures", len(failures))
if adapter_status:
    raise SystemExit(f"Adapted arc differences: {count_cases + coordinate_cases}/1000000")
