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
    assert int(claim["rung"]) == stage and claim["k_paths"]
    assert claim["status"] == ("replayed" if claim["kind"] == "test" else "complete")
    for entry in claim["k_paths"].split():
        source = (q.parent / entry).resolve()
        assert source.is_relative_to(q) and source.is_file()
assert sum(int(c["rust_lines"]) for c in claims) == 1207

tests = re.search(r"(\d+)/(\d+) passed", Path("tests.log").read_text())
assert tests and tests[1] == tests[2]
assert Path("wasm.log").read_text().strip() == "Wasm tests passed " + tests[1]
failures = Path("faults.log").read_text()
faults = re.findall(r"FAIL (test_gc_queue_mut\w+)", failures)
assert len(set(faults)) == len(faults) == failures.count("FAIL ") and faults
assert len(faults) == len(re.findall(r"^pub fn test_gc_queue_mut", Path("faults.lsrk").read_text(), re.M))
assert f"{tests[1]}/{int(tests[1])+len(faults)} passed" in failures
vectors = {}
for name in ("guards.txt", "traces.txt", "admissions.txt", "normalized.txt"):
    assert sha(name) == sha(q / "oracle" / name)
    vectors[name] = dict(rows=len(Path(name).read_text().splitlines()), sha256=sha(name))
observer = rust("observer")
def passed(path):
    return set(re.findall(r"^test (\S+) \.\.\. ok$", Path(path).read_text(), re.M))


# Name every case in the assigned source at this pin, including the
# extra held case enabled only by the two-contact build.
modules = {"queued_tests": "sim::queued_tests", "input_recording": "sim::input_recording::tests"}
assigned = {}
extra = set()
for file in owned:
    path = Path(os.environ["RUST_TREE"]) / file
    module = modules.get(path.stem, path.stem)
    prefix = "" if module == "development" else module + "::"
    for contact, name in re.findall(r"(#\[cfg\(exact_game_two_contacts\)\]\s*)?#\[test\]\s+fn (\w+)", path.read_text()):
        assigned.setdefault(module, set()).add(prefix + name)
        if contact:
            extra.add(prefix + name)
expected = set.union(*assigned.values())
assert extra and expected == passed("observer.log") and len(expected) == observer["passed"]
calls = Path("observed").read_text().splitlines()
assert {s.split()[1] for s in calls} == set(Path("admissions.txt").read_text().splitlines())
generated = re.fullmatch(r"Generated (\d+) cases per entry, (\d+) decoded, (\d+) malformed",
                         Path("generated.log").read_text().strip())
assert generated
total, decoded, malformed = map(int, generated.groups())
assert total >= 1_000_000 and decoded + malformed == total and min(decoded, malformed)>0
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
                         "python3 oracle/mutations.py (laser test faults.lsrk)", "bash oracle/wasm.sh",
                         "bash oracle/generated.sh"],
               generated=dict(per_entry=total, decoded=decoded, malformed=malformed),
               normalized=rust("normalized"), observer=observer, calls=len(calls), vectors=vectors, three_arm=int(tests[1]),
               wasm32=int(tests[1]), refused=faults),
)
if stage == 3:
    from skip import returns, changes
    diagnostics = int(re.search(r"Matching diagnostics (\d+)",Path("bypass.log").read_text())[1])
    bypasses = re.findall(r"^Rejected bypass (\w+)$",Path("bypass.log").read_text(),re.M)
    assert sorted(bypasses)==sorted(returns)
    probe = Path("bypass.log").read_text()
    changed = re.findall(r"^Rejected changed result (\w+) (\w+)$",probe,re.M)
    assert sorted(changed)==sorted((name, fn) for name,(fn,_) in changes.items())
    assert "Matching wide admission true 0" in probe
    receipt["rung3"] = dict(
        rejected_bypasses=bypasses, matching_diagnostic_lines=diagnostics,
        rejected_k_results=dict(changed), wide_message_bytes=1 << 32,
        files=owned,
        commands=["cargo test --offline --locked -p exact-game-core",
                  "cargo test --offline --locked -p exact-game-replay",
                  "RUSTFLAGS includes --cfg exact_game_two_contacts for cargo test --offline --locked -p exact-game-core --test suite held::",
                  "bash oracle/bypass.sh"],
        core=rust("core"), replay=rust("replay"), contacts=rust("contacts"),
        bun=subprocess.check_output(["bun", "--version"], text=True).strip(),
    )
    core = Path("core.log").read_text()
    default = passed("core.log")
    assert expected - extra <= default
    assert assigned["held"] == passed("contacts.log")
    receipt["rung3"]["assigned_default_cases"] = {
        module: len(names & default) for module, names in assigned.items()
    }
    assert "test every_test_file_is_registered ... ok" in core
Path("evidence.json").write_text(json.dumps(receipt, indent=2) + "\n")
