"""Only publish evidence backed by successful commands and complete counts."""
from pathlib import Path
from results import validate
import csv
import hashlib
import json
import os
import platform
import re
import subprocess

root = Path(os.environ["RUST_TREE"])
d = Path(os.environ["d"])


def read(name):
    return json.loads((d / name).read_text())


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def counts(log):
    tests = {}
    for section in (d/log).read_text().split("Running ")[1:]:
        title = section.splitlines()[0]
        if title.startswith("unittests"):
            name = re.search(r"\b(exact_num|exact_color)-[a-f0-9]+", title)[1].replace("_", "-")
        else:
            name = Path(title.split()[0]).stem
        found = re.search(r"test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored; \d+ measured; (\d+) filtered out", section)
        assert found and name not in tests, title
        passed, failed, ignored, filtered = map(int, found.groups())
        assert not (failed or ignored or filtered), title
        tests[name] = dict(passed=passed, failed=failed, ignored=ignored)
    return tests


stock, adapter = counts("reference.log"), counts("adapter.log")
for name, floor in [("exact-num", 17), ("custom", 8), ("color_edges", 2)]:
    assert stock[name] == adapter[name] and stock[name]["passed"] >= floor
assert adapter["exact-color"]["passed"] >= 22 and adapter["limits"]["passed"] >= 1
sensitivity = (d/"sensitivity.log").read_text().splitlines()
assert sensitivity == ["fast-window decimal_window refused", "digit-loop seventeen_digits refused"]
observed = (d/"observe.log").read_text().splitlines()
adapter_count, bypass_count = [
    tuple(map(int, re.fullmatch(label+r" probes=(\d+) missed=(\d+)", line).groups()))
    for line, label in zip(observed, ["adapter", "stock"])
]
assert adapter_count[0] > 0 and adapter_count[1] == 0 and bypass_count == (adapter_count[0],)*2
lib = read("build.json")
assert lib["ok"] and lib["verification_mode"] == "lean4"
proof = {}
for target in ["native64", "wasm32"]:
    report = read(target+".verify")
    assert report["ok"] and report["lean_certify_ok"] and report["verification_mode"] == "lean4"
    approved, total = report["lean_approved_sites"], report["lean_total_sites"]
    assert (approved, total) == (lib["lean_approved"], lib["lean_total"])
    proof[target] = dict(approved=approved, total=total, residual=total-approved)
batches = read("batches.json")
assert batches["complete_entries"] == batches["shards"]
assert batches["sha256"] == sha(d/"cases.bin")
assert batches["vectors"] == 1837619
assert batches["arms"] == ["native-o3", "native-asan-ubsan", "pilot"]
harvested = int(re.search(r"(\d+) Rust vectors harvested", (d/"harvest.log").read_text())[1])
assert harvested == batches["vectors"]
direct = read("literals.json")["passed"] - (d/"extra.lsrk").read_text().count("pub fn test_num_oracle_")
assert direct == (d/"direct.lsrk").read_text().count("pub fn test_num_") >= 34
extra = (d/"extra.lsrk").read_text().count("pub fn test_num_oracle_")
literal = read("literals.json")
assert validate(d/"literals.lsrk", literal) == direct+extra
assert literal["ok"] and literal["passed"] == direct+extra and extra >= 99
assert literal["arms"] == batches["arms"]
refused = (d/"refused.log").read_text().splitlines()
assert len(refused) >= 60 and all("FAIL test_num_" in row or "refused binary case" in row for row in refused)
assert len({row.split()[0] for row in refused}) == len(refused)
# The exploratory run is archived. Every non-equivalent survivor and
# timeout must now have a live failing test, including all second-round seeds.
with open("oracle/kmutate.tsv") as f:
    sweep = list(csv.DictReader(f, delimiter="\t"))
with open("mutation-survivors.tsv") as f:
    equivalent = list(csv.DictReader(f, delimiter="\t"))
assert all(r["result"] in {"SURVIVED", "refused", "timeout"} for r in sweep)
outcomes = {key: sum(r["result"] == key for r in sweep) for key in ("SURVIVED", "refused", "timeout")}
retested = sum(row.startswith("sweep-") for row in refused)
assert retested + len(equivalent) == outcomes["SURVIVED"] + outcomes["timeout"]
plan_seeds = sum(row.startswith("plan-") for row in refused)
assert plan_seeds >= 6 and len(refused) == 60 + retested + plan_seeds
with open("oracle/plan-sweep.tsv") as f:
    plan = list(csv.DictReader(f, delimiter="\t"))
assert plan and all(row["file"] == "piece.lsrk" and row["result"] in ("refused", "SURVIVED") for row in plan)
rechecked = {f"plan-sweep-{row['line']}" for row in plan if row["result"] == "SURVIVED"}
assert rechecked == {line.split()[0] for line in refused if line.startswith("plan-sweep-")}
for key in ["reject-fields", "segment-origin", "segment-refusal-cursor", "css-sign-reset", "percent-multiply"]:
    assert any(row.startswith(key+" ") and "FAIL test_num_" in row for row in refused)
runs = []
for log in ["normal.log", "all-checks.log"]:
    result = (d/log).read_text()
    assert f"{direct}/{direct} passed" in result
    native = int(re.search(r"^(\d+) K oracle records passed", result, re.M)[1])
    wasm_tests, wasm = map(int, re.search(r"wasm32 passed (\d+) tests and (\d+) K oracle records", result).groups())
    strings = int(re.search(r"standalone wasm32 matched (\d+) Node strings", result)[1])
    more = {k: int(n) for k, n in re.findall(r"(\w+)=(\d+)", re.search(r"^native_counts .*", result, re.M)[0])}
    more.update({k: int(n) for k,n in re.findall(r"(\w+)=(\d+)", re.search(r"^generated .*", result, re.M)[0])})
    for k, minimum in dict(float_writes=10, decimals=2_000_000, templates=1_000_000, malformed=125000, tags=256).items():
        assert more[k] >= minimum
    assert native == wasm == harvested and wasm_tests == direct and strings >= 20000
    for k, minimum in dict(css_tuples=20000, basis_points=20000, dates=801005,
                           names=19, debug=80, template_writes=30000, utf8=131072).items():
        assert more[k] >= minimum
    runs.append((native, more, strings))
assert runs[0] == runs[1]
normal = read("normal-build.json")
forced = read("replay-build.json")
assert forced["checks_elided"] == 0 and forced["checks_emitted"] == normal["checks_elided"]+normal["checks_emitted"]
rows = list(csv.DictReader(Path("coverage.csv").open()))
assert len(rows) == 8 and sum(int(row["rust_lines"]) for row in rows) == 2175
for row in rows:
    assert len((root/row["rust_path"]).read_text().split("\n")) == int(row["rust_lines"])
    assert all(Path(k).is_file() for k in row["k_paths"].split())
    assert int(row["rung"]) <= 3

source_hashes = {row["rust_path"]: sha(root/row["rust_path"]) for row in rows}
source_hashes["color/src/lib.rs"] = sha(root/"color/src/lib.rs")
evidence = {
    "crate": "exact-num",
    "rust_pin": os.getenv("EXACT3_PIN"),
    "laser_pin": os.getenv("K_PIN"),
    "pin_source": "EXACT3_PIN and K_PIN as supplied, null if absent",
    "source_sha256": source_hashes,
    "host": platform.platform(),
    "rustc": subprocess.check_output(["rustc", "-V"], cwd=root, text=True).strip(),
    "vendored_base": Path("vendor/base/text.sha256").read_text().strip(),
    "laser_sha256": sha(Path(os.environ["LASER"])),
    "library_sha256": sha(d/"num.lsrk"),
    "command": "./check.sh",
    "rung": 3,
    "rungs": {
        "1": {
            "commands": ["bash oracle/join.sh", "bash oracle/build.sh",
                         "laser verify num.lsrk --target={native64,wasm32} --lean --json",
                         "laser build num.lsrk --target={native64,wasm32} --lean --release"],
            "lean": proof,
            "wasm_bytes": (d/"num.wasm").stat().st_size,
        },
        "2": {
            "commands": ["bash oracle/stock.sh", "bash oracle/harvest.sh",
                         "laser test literals.lsrk --target=native64 --json", "python3 oracle/batches.py",
                         "python3 oracle/mutate.py", "bash oracle/build.sh", "bash oracle/build.sh --force-all-checks"],
            "rust_tests": stock["exact-num"]["passed"],
            "reference": stock,
            "report_version": literal["test_report_version"],
            "three_arm_binary": batches,
            "three_arm_literal_vectors": extra,
            "literal_sha256": sha(d/"extra.lsrk"),
            "direct_tests": direct,
            "mutations_refused": len(refused),
            "kmutate": {
                "initial_laser_pin": "dc92ac9bdf9c69cb80b57c2959c232341494323a",
                "plan_sweep": {
                    "laser_pin": "3214567e49a7c269f30b969994aa3e2fde1541a2",
                    "files": ["piece.lsrk", "records.lsrk"],
                    "results": "oracle/plan-sweep.tsv",
                    "sha256": sha(Path("oracle/plan-sweep.tsv")),
                    "retested_and_refused": len(rechecked),
                    "sampled": len(plan), "refused": sum(row["result"] == "refused" for row in plan),
                },
                "initial_results": "oracle/kmutate.tsv",
                "sha256": sha(Path("oracle/kmutate.tsv")),
                "sampled": len(sweep), "outcomes": outcomes,
                "equivalent": len(equivalent), "retested_and_refused": retested,
            },
            "mutations": {line.split()[0]: line.split("FAIL ")[-1].split(":")[0]
                          if "FAIL " in line else line.split(" ", 1)[1] for line in refused},
            "native_and_wasm_vectors_each_normal_and_forced": native,
            "forced_checks_emitted": forced["checks_emitted"],
            "native_additional": more,
            "wasm_node_strings": strings,
        },
        "3": {
            "commands": ["bash oracle/integrate.sh", "python3 oracle/observe.py", "python3 oracle/sensitivity.py",
                         "cargo test --offline --locked --release -j 1 -p exact-num -p exact-color -- --test-threads=1"],
            "adapter": "oracle/adapter",
            "tests_passed": {k: v["passed"] for k, v in adapter.items()},
            "failed": sum(v["failed"] for v in adapter.values()),
            "ignored": sum(v["ignored"] for v in adapter.values()),
            "adapter_probes": adapter_count[0],
            "rust_bypasses_detected": bypass_count[1],
            "dependent_sensitivity": sensitivity,
        },
    },
}
Path("evidence.json").write_text(json.dumps(evidence, indent=2)+"\n")
print("exact-num rung 3 evidence written")
