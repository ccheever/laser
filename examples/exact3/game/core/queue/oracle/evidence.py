"""Issue a receipt for the commands that ran in this scratch tree."""
import csv
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess
import sys

q = Path(os.environ["Q"])
stage = int(sys.argv[1])


def sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def pin(name):
    if name == "compiler":
        return os.environ.get("LASER_PIN") or os.environ["K_PIN"]
    return os.environ["EXACT3_PIN"]


def lean(target):
    d = json.loads(Path(target + ".json").read_text())
    assert d["ok"] and d["lean_certify_ok"] and d["verification_mode"] == "lean4"
    approved = d["lean_approved_sites"]
    return dict(approved=approved, residual=d["lean_total_sites"] - approved)


def rust(file):
    log = Path(file + ".log").read_text()
    results = re.findall(r"test result: ok\. (\d+) passed; 0 failed; (\d+) ignored;", log)
    assert "test result: FAILED" not in log and results
    assert sum(int(a) for a, _ in results) > 0
    return dict(passed=sum(int(a) for a, _ in results), ignored=sum(int(b) for _, b in results), failed=0)


with (q.parent / "GROUPS.tsv").open() as plan:
    owned = next(row["paths"].split(",") for row in csv.DictReader(plan, delimiter="\t")
                 if row["group"] == "queue")
with (q / "coverage.csv").open() as ledger:
    claims = list(csv.DictReader(ledger))
assert len(claims) == len(owned) == 7 and set(owned) == {c["rust_path"] for c in claims}
for claim in claims:
    reference = Path(os.environ["RUST_TREE"]) / claim["rust_path"]
    assert reference.read_bytes().count(b"\n") == int(claim["rust_lines"])
    assert int(claim["rung"]) <= stage and claim["k_paths"]
    for entry in claim["k_paths"].split():
        source = (q.parent / entry).resolve()
        assert source.is_relative_to(q) and source.is_file()
assert sum(int(c["rust_lines"]) for c in claims) == 1207

tests = re.search(r"(\d+)/(\d+) passed", Path("tests.log").read_text())
assert tests and tests[1] == tests[2]
assert Path("wasm.log").read_text().strip() == "Wasm tests passed " + tests[1]
failures = Path("faults.log").read_text()
faults = re.findall(r"FAIL (test_gc_queue_mut\w+)", failures)
assert len(set(faults)) == 36 and failures.count("FAIL ") == 36
assert f"{tests[1]}/{int(tests[1])+len(faults)} passed" in failures
vectors = {}
for name in ("guards.txt", "traces.txt", "admissions.txt", "normalized.txt"):
    assert sha(name) == sha(q / "oracle" / name)
    vectors[name] = dict(rows=len(Path(name).read_text().splitlines()), sha256=sha(name))
observer = rust("observer")
assert observer["passed"] == 25
calls = Path("observed").read_text().splitlines()
assert {s.split()[1] for s in calls} == set(Path("admissions.txt").read_text().splitlines())
receipt = dict(
    compiler=pin("compiler"), exact3=pin("exact3"), host=platform.platform(),
    rustc=subprocess.check_output(["rustc", "--version"], text=True).strip(),
    laser_sha256=sha(shutil.which(os.environ["LASER"])), joined_sha256=sha("queue.lsrk"),
    native_archive_sha256=sha("libqueue.a"), wasm_sha256=sha("queue.wasm"),
    rung1=dict(commands=["laser verify queue.lsrk --lean --target=TARGET --json",
                         "laser build queue.lsrk --lean --release --target=native64 --emit-abi abi --static-lib libqueue.a",
                         "laser build queue.lsrk --lean --release --target=wasm32 -o queue.wasm"],
               native64=lean("native64"), wasm32=lean("wasm32")),
    rung2=dict(commands=["bash oracle/stock.sh", "bash oracle/harvest.sh", "laser test tests.lsrk",
                         "python3 oracle/mutations.py (laser test faults.lsrk)", "bash oracle/wasm.sh"],
               normalized=rust("normalized"), observer=observer, calls=len(calls), vectors=vectors, three_arm=int(tests[1]),
               wasm32=int(tests[1]), refused=faults),
)
if stage == 3:
    receipt["rung3"] = dict(
        files=owned,
        commands=["cargo test --offline --locked -p exact-game-core",
                  "cargo test --offline --locked -p exact-game-replay",
                  "RUSTFLAGS includes --cfg exact_game_two_contacts for cargo test --offline --locked -p exact-game-core --test suite held::"],
        core=rust("core"), replay=rust("replay"), contacts=rust("contacts"),
        bun=subprocess.check_output(["bun", "--version"], text=True).strip(),
    )
    cases = {}
    core = Path("core.log").read_text()
    for module in ("sim::queued_tests", "sim::input_recording::tests", "held", "queued", "input_current"):
        cases[module] = len(re.findall(r"^test " + module + r"::.* \.\.\. ok$", core, re.M))

    start = core.index("Running tests/development.rs")
    cases["development"] = int(re.search(r"test result: ok\. (\d+) passed", core[start:])[1])
    assert cases == {"sim::queued_tests": 2, "sim::input_recording::tests": 1,
                     "held": 6, "queued": 2, "input_current": 8, "development": 5}
    assert receipt["rung3"]["contacts"]["passed"] == 7
    assert "test held::two_contacts_keep_their_own_anchors_through_a_save_and_either_release_order ... ok" in Path("contacts.log").read_text()
    receipt["rung3"]["assigned_default_cases"] = cases
    assert "test every_test_file_is_registered ... ok" in core
(q / "evidence.json").write_text(json.dumps(receipt, indent=2) + "\n")
