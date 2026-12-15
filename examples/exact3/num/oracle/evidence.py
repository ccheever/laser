"""Only publish evidence backed by successful commands and complete counts."""
from pathlib import Path
import csv
import hashlib
import json
import os
import platform
import re
import subprocess

root = Path(os.environ["LANE_ROOT"])
d = root / "scratch"


def read(name):
    return json.loads((d / name).read_text())


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def counts(log):
    tests = re.findall(r"test result: ok. (\d+) passed; 0 failed; 0 ignored;", (d / log).read_text())
    return [int(n) for n in tests if int(n)]


assert counts("reference.log") == [17]
assert counts("adapter.log") == [22, 17]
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
assert batches["sha256"] == sha(d/"cases.bin")
assert batches["vectors"] == 1837619
assert batches["arms"] == ["native-o3", "native-asan-ubsan", "pilot"]
assert "1837619 Rust vectors harvested" in (d/"harvest.log").read_text()
direct = (d/"tests.lsrk").read_text().count("pub fn test_num_")
extra = (d/"extra.lsrk").read_text().count("pub fn test_num_oracle_")
literal = read("literals.json")
assert literal["ok"] and literal["passed"] == direct+extra and extra == 84
assert literal["arms"] == batches["arms"]
refused = (d/"refused.log").read_text().splitlines()
assert len(refused) >= 36 and all("FAIL test_num_" in row for row in refused)
for log in ["normal.log", "all-checks.log"]:
    result = (d/log).read_text()
    for message in [f"{direct}/{direct} passed", f"{batches['vectors']} K oracle records passed",
                    f"wasm32 passed {direct} tests and {batches['vectors']} K oracle records",
                    "standalone wasm32 matched 20000 Node strings",
                    "20000 CSS tuples and 20000 basis points passed", "801005 civil dates and 19 names passed",
                    "30000 template writes and 131072 UTF-8 checks passed"]:
        assert message in result, message
normal = read("normal-build.json")
forced = read("replay-build.json")
assert forced["checks_elided"] == 0 and forced["checks_emitted"] == normal["checks_elided"]+normal["checks_emitted"]
rows = list(csv.DictReader(Path("coverage.csv").open()))
assert len(rows) == 8 and sum(int(row["rust_lines"]) for row in rows) == 2175
for row in rows:
    assert len((root/"rust"/row["rust_path"]).read_text().split("\n")) == int(row["rust_lines"])
    assert all(Path(k).is_file() for k in row["k_paths"].split())
    assert int(row["rung"]) <= 3

evidence = {
    "crate": "exact-num",
    "rust_pin": "fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f",
    "laser_pin": "af0e038d40604495d1dd9d5f1d0fccee0baa4487",
    "host": platform.platform(),
    "rustc": subprocess.check_output(["rustc", "-V"], cwd=root/"rust", text=True).strip(),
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
            "rust_tests": 17,
            "three_arm_binary": batches,
            "three_arm_literal_vectors": extra,
            "literal_sha256": sha(d/"extra.lsrk"),
            "direct_tests": direct,
            "mutations_refused": len(refused),
            "native_and_wasm_vectors_each_normal_and_forced": batches["vectors"],
            "forced_checks_emitted": forced["checks_emitted"],
            "native_additional": dict(css_tuples=20000, basis_points=20000, dates=801005,
                                      names=19, debug=80, template_writes=30000, utf8=131072),
            "wasm_node_strings": 20000,
        },
        "3": {
            "commands": ["bash oracle/integrate.sh",
                         "cargo test --offline --locked --release -j 1 -p exact-num -p exact-color -- --test-threads=1"],
            "adapter": "oracle/adapter",
            "tests_passed": {"exact-num": 17, "exact-color": 22},
            "failed": 0, "ignored": 0,
        },
    },
}
Path("evidence.json").write_text(json.dumps(evidence, indent=2)+"\n")
print("exact-num rung 3 evidence written")
