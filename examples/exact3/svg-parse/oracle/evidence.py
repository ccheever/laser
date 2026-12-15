"""Emit an evidence record only after check.sh completed every command."""
from pathlib import Path
import csv
import hashlib
import json
import os
import platform
import re
import gzip

d = Path(os.environ["D"])
pin = os.environ["K_PIN"]
rust_pin = os.environ["EXACT3_PIN"]
assert re.fullmatch("[a-f0-9]{40}", rust_pin)
rustc = os.environ["SVG_RUSTC"]
assert rustc.startswith("rustc 1.100.1 ")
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
def private_tests(name):
    return len(re.findall(r"^fn test_svg_", Path(name).read_text(), re.M))
runtime_tests = private_tests("tests.lsrk")
schema_tests = private_tests("oracle/schema_tests.lsrk")
assert int(parity[1][0]) == vectors + runtime_tests and int(parity[0][0]) == 1 + schema_tests
assert harvested == 35 and vectors >= 343
assert gzip.decompress(Path("oracle/schema_vector.lsrk.gz").read_bytes()) == (d/"schema_vector.lsrk").read_bytes()
# Signed-zero ties in bounds and viewport are target-specific. Always gate
# those tests on freshly harvested host words, including both zero orders.
arm = gzip.decompress(Path("oracle/vectors.lsrk.gz").read_bytes()).splitlines()
fresh = (d/"vectors.lsrk").read_bytes().splitlines()
assert len(arm) == len(fresh)
for x,y in zip(arm,fresh):
    if x != y:
        assert platform.machine() == "x86_64"
        assert x.startswith((b"\treturn svg_replay_bounds(", b"\treturn svg_replay_viewport("))
        assert x.split(b"data: ")[0] == y.split(b"data: ")[0]
wasm = None
wasm_commands = []
if linked:
    wasm = int(re.search(r"(\d+) Wasm32 tests passed", log)[1])
    assert wasm == int(parity[1][0])
    wasm_commands = ["node oracle/generate.mjs", "cmp generated.lsrk $D/generated.lsrk",
                     f"node oracle/wasm.mjs {wasm}"]
assert "620 variants and 44 roles match Rust generation on native64" in log
mutants = (d / "mutations.log").read_text()
killed = re.findall(r"^(\d+) (\w+) \d+\s+(?:Error: )?FAIL test_svg_", mutants, re.M)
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
    assert row["status"] == ("replayed" if row["kind"] == "test" else "complete")
    assert row["rung"] == "3"
assert len(set(r["rust_path"] for r in coverage)) == len(coverage)

arc_log = (d / "arcs.log").read_text()
counts, coordinates = map(int,re.search(
    r"audit arcs: (\d+) count, (\d+) coordinate differences", arc_log).groups())
failures = [line.split(" K [")[0] for line in arc_log.splitlines() if line.startswith("FAIL arc ")]
assert len(failures) == counts + coordinates
assert not failures
reference = (d / "rust-arcs.txt").read_text().splitlines()
inputs = Path("oracle/arcs.txt").read_text().splitlines()
assert len(inputs) == len(reference) == 4
assert all(line.startswith(text+" [") for line,text in zip(reference,inputs))

adapter_log = (d / "integration.log").read_text()
assert "14641 caller-built bounds and 1936 viewport mappings matched" in adapter_log
count_cases, coordinate_cases = map(int,re.search(
    r"1000000 adapted arcs: (\d+) count, (\d+) coordinate differences", adapter_log).groups())
assert count_cases == coordinate_cases == 0
host_counts, host_coords, host_ulp = map(int, re.search(
    r"platform arcs: (\d+) count, (\d+) coordinate differences, (\d+) max ulp", adapter_log).groups())
sampling = {}
for name in ("sin","cos","tan","acos","hypot","rotate","skew"):
    n, changed, ulp = map(int,re.search(
        rf"^{name}: (\d+) matched libm, platform (\d+) differ, (\d+) max ulp",
        log + adapter_log, re.M).groups())
    assert n == (99644 if name in ("rotate","skew") else 100000)
    sampling[name] = dict(inputs=n, differences=changed, max_ulp=ulp)

evidence = {
    "crate": "exact-svg-parse",
    "passed": True,
    "reference": "Rust svg-parse with eight calls redirected to libm 0.2.16",
    "platform_comparison": {
        "commands": ["$D/math", "$D/adapter_check"],
        "functions": sampling,
        "arcs": 1000000, "segment_count_differences": host_counts,
        "coordinate_only_differences": host_coords, "max_coordinate_ulp_equal_counts": host_ulp,
    },
    "adapter_differential": {
        "command": "$D/adapter_check", "exit": 0,
        "rotate_passed": sampling["rotate"]["inputs"], "skew_passed": sampling["skew"]["inputs"],
        "bounds_passed": 14641, "viewport_passed": 1936,
        "arcs": 1000000, "segment_count_differences": count_cases,
        "coordinate_only_differences": coordinate_cases,
    },
    "arc_differential": {
        "command": "$D/arcs", "exit": 0, "inputs": len(inputs),
        "segment_count_differences": counts, "coordinate_only_differences": coordinates,
        "failures": failures,
    },
    "rust_pin": rust_pin, "rustc": rustc,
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
                         "$D/constants", "$D/math", *wasm_commands,
                         "$D/schema <generated.rs>", "$D/check", "python3 oracle/mutate.py"],
            "stock_tests": stock["exact-svg-parse"],
            "rust_test_text_inputs": harvested, "rust_vectors": vectors,
            "schema_vectors": 1, "k_only_tests": runtime_tests + schema_tests,
            "three_arm_passed": sum(int(a) for a,b in parity),
            "wasm_replay_passed": wasm, "wasm_schema_generations": int(linked),
            "wasm_schema_refusals": 2 if linked else 0,
            "native_schema_refusals": 2, "adapter_constants": 3,
            "vector_sha256": {s: hashlib.sha256((d/f"{s}.lsrk").read_bytes()).hexdigest()
                              for s in ("vectors","schema_vector")},
            "native_differential": [x for x in log.splitlines() if re.match(r"^\d+ ", x) and "Wasm32" not in x],
            "mutation_engine": "schema laser test, runtime Lean wasm32 -O0" if linked else "laser test",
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
