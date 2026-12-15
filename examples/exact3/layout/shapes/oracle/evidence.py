"""Summarize only successful checks, after check.sh has run every stage."""
import csv
import hashlib
import json
import os
from pathlib import Path
import platform
import re

d = Path(os.environ["TMPDIR"])
root = Path(os.environ["RUST_TREE"])

def read(name):
    return (d / name).read_text()


def cargo(name):
    log = read(name + ".log")
    results = re.findall(r"test result: ok\. (\d+) passed; 0 failed; (\d+) ignored;", log)
    assert results and "test result: FAILED" not in log
    return {"passed": sum(int(p) for p, _ in results), "ignored": sum(int(i) for _, i in results),
            "band_calls": log.count("shapes-k band"), "edge_calls": log.count("shapes-k edge")}


def lean(module, target):
    data = json.loads(read(f"{module}-{target}.json"))
    assert data["verification_mode"] == "lean4" and data["ok"] and data["lean_certify_ok"]
    approved = data["lean_approved_sites"]
    total = data["lean_total_sites"]
    assert total - approved == len(data["lean_residuals"])
    return {"approved": approved, "residual": total - approved, "total": total}


rows = list(csv.DictReader(Path("coverage.csv").open()))
assert len(rows) == 4 and len({r["rust_path"] for r in rows}) == 4
for row in rows:
    path = root / row["rust_path"]
    assert path.read_bytes().count(b"\n") == int(row["rust_lines"])
    assert row["status"] == ("replayed" if row["kind"] == "test" else "complete") and 1 <= int(row["rung"]) <= 3
    assert all(Path(k).is_file() for k in row["k_paths"].split())

targets = ["native64", "wasm32"]
modules = ["library", "shapes"]
commands = [f"laser verify $TMPDIR/{m}.lsrk --target={t} --lean --json"
            for t in targets for m in modules]
commands.append("laser build $TMPDIR/library.lsrk --target=native64 --release --lean --emit-abi $TMPDIR/native --json")
builds = [json.loads(read("build-library.json"))]
assert all(b["ok"] for b in builds)
verified = {t: {m: lean(m, t) for m in modules} for t in targets}
first = {"commands": commands, "builds": len(builds),
         "verifications": sum(map(len, verified.values())),
         "lean": verified}

batches = json.loads(read("vectors.json"))
cases = sum(b["count"] for b in batches)
vectors = (d / "cases.jsonl").read_bytes()
assert cases == len(vectors.splitlines()) == 44467
if platform.system() == "Darwin" and platform.machine() == "arm64":
    assert vectors.splitlines()[48:54] == Path("oracle/polygons.jsonl").read_bytes().splitlines()
fixtures = {name: int(n) for name, n in re.findall(r"^fixture (\w+) (\d+)$", read("harvest.log"), re.M)}
assert len(fixtures) == 7 and sum(fixtures.values()) == 32
tests = json.loads(read("tests.json"))
assert tests["ok"] and tests["passed"] == read("shapes.lsrk").count("fn test_sh_") and tests["failed"] == 0
mutations = re.findall(r"^rejected (.+)$", read("mutations.log"), re.M)
assert len(mutations) >= 72 and f"{len(mutations)} of {len(mutations)} rejected []" in read("mutations.log")
reference = cargo("reference")
assert reference["passed"] == 7 and not reference["ignored"]
second = {
    "commands": [
        "python3 oracle/hypot_check.py", "$TMPDIR/release/compare pyth",
        "python3 oracle/reference.py", "bash oracle/harvest.sh", "python3 oracle/vectors.py",
        "laser test $TMPDIR/vectors.lsrk --target=native64 --json",
        "laser test $TMPDIR/shapes.lsrk --target=native64 --json",
        "python3 oracle/mutations.py",
    ],
    "oracle_tests": reference["passed"], "fixture_calls": fixtures,
    "vector_sha256": hashlib.sha256(vectors).hexdigest(),
    "laser_test_runs": len(batches) + 1, "arms": tests["arms"],
    "vector_batches": sum(b["tests"] for b in batches), "bands_per_arm": cases,
    "edges_per_arm": cases * 2, "standalone_tests": tests["passed"],
    "mutations_rejected": len(mutations), "mutations": mutations, "replay": {},
}
hypot = re.search(r"(\d+) agreed, (\d+) disagreed, (\d+) general pairs", read("hypot.log"))
assert hypot and read("hypot.log").count("stream verified") == 2
assert int(hypot[1])+int(hypot[2]) == 3000042 and int(hypot[3]) == 100000
second["hypot"] = dict(zip(["agree", "disagree", "general"], map(int,hypot.groups())))
targeted = re.search(r"targeted (\d+) bands, (\d+) edges", read("pyth.log"))
assert targeted and int(targeted[1]) == 3000000 and int(targeted[2]) == 6000000
second["additional_native_release"] = {"bands": int(targeted[1]), "edges": int(targeted[2])}
for mode in ["release", "forced"]:
    flag = " --force-all-checks" if mode == "forced" else ""
    base = f"$TMPDIR/{mode}"
    for target in targets:
        output = f"--emit-abi {base} --json" if target == "native64" else f"-o {base}/shapes.wasm"
        second["commands"].append(f"laser build $TMPDIR/shapes.lsrk --target={target} --release --lean{flag} {output}")
    second["commands"].extend([f"SHAPE_CASES={base}/replay.jsonl {base}/compare",
                               f"cmp {base}/replay.jsonl $TMPDIR/cases.jsonl",
                               f"node oracle/replay.mjs {base}/shapes.wasm $TMPDIR/cases.jsonl"])
    native = re.search(r"(\d+) bands, (\d+) edges, (\d+) capacity refusals", read(mode + "/native.log"))
    wasm = re.search(r"Wasm passed (\d+) tests, (\d+) bands, (\d+) edges, (\d+) retries", read(mode + "/wasm.log"))
    assert native and wasm and list(map(int, wasm.groups()[:3])) == [tests["passed"], cases, 2 * cases]
    assert list(map(int, native.groups()[:2])) == [cases, 2 * cases]
    assert int(wasm[4]) == int(native[3]) > 0
    second["replay"][mode] = {"bands_per_target": cases, "edges_per_target": cases * 2,
                              "native_retries": int(native[3]), "wasm_tests": int(wasm[1]),
                              "wasm_retries": int(wasm[4])}

third = {"commands": ["bash oracle/adapter/run.sh"]}
for package in ["exact-layout-shapes", "exact-layout-block"]:
    third["commands"].append(f"cargo test --offline --locked -p {package} -- --nocapture --test-threads=1")
    third[package] = cargo(package)
    assert third[package]["passed"] > 0 and third[package]["band_calls"] > 0
assert third["exact-layout-shapes"]["passed"] == 7 and third["exact-layout-shapes"]["edge_calls"] > 0
assert "All checks passed" in read("gate.log")
evidence = {
    "crate": "exact-layout-shapes", "exact3_pin": os.environ["EXACT_PIN"],
    "compiler_pin": os.environ["SHAPE_PIN"], "host": platform.platform(),
    "library_sha256": hashlib.sha256((d / "library.lsrk").read_bytes()).hexdigest(),
    "unit_snapshot": Path("vendor/unit/SNAPSHOT").read_text().strip(),
    "command": "./check.sh", "rungs": {"1": first, "2": second, "3": third},
    "repository": {"command": "npm run check", "groups_passed": len(re.findall("^Checking ", read("gate.log"), re.M))},
    "files": {row["rust_path"]: int(row["rung"]) for row in rows},
}
Path("evidence.json").write_text(json.dumps(evidence, indent=2) + "\n")
print("Evidence written for", cases, "bands and", third["exact-layout-block"]["passed"], "dependent tests")
