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
            "constructor_calls": log.count("shapes-k new"),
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
assert cases == len(vectors.splitlines()) > 0
assert vectors.splitlines()[48:56] == Path("oracle/polygons.jsonl").read_bytes().splitlines()
assert vectors.splitlines()[59:62] == Path("oracle/horizontal.jsonl").read_bytes().splitlines()
assert set(Path("oracle/boundaries.jsonl").read_bytes().splitlines()) <= set(vectors.splitlines())
fixtures = {name: int(n) for name, n in re.findall(r"^fixture (\w+) (\d+)$", read("harvest.log"), re.M)}
assert fixtures and sum(fixtures.values()) == len(Path("oracle/fixtures.jsonl").read_bytes().splitlines())
tests = json.loads(read("tests.json"))
assert tests["ok"] and tests["passed"] == read("shapes.lsrk").count("fn test_sh_") and tests["failed"] == 0
mutations = re.findall(r"^rejected (.+)$", read("mutations.log"), re.M)
assert len(mutations) >= 76 and f"{len(mutations)} of {len(mutations)} rejected []" in read("mutations.log")
reference = cargo("reference")
assert reference["passed"] == len(fixtures) and not reference["ignored"]
second = {
    "commands": [
        "$TMPDIR/release/compare math", "$TMPDIR/release/compare pyth", "$TMPDIR/release/compare near",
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
math = re.findall(r"math (\w+) (\d+) inputs, (\d+) different, (\d+) max ulp", read("hypot.log"))
assert len(math) == 6
second["math_vs_platform"] = {name: dict(inputs=int(n), different=int(delta), max_ulp=int(ulp))
                              for name,n,delta,ulp in math}
second["oracle"] = "Rust with libm 0.2.16 hypot and sqrt"
second["platform_comparison"] = {}
for name in ("harvest", "pyth", "near"):
    log = read(name+".log")
    sample = re.search(r"platform (\d+) bands, (\d+) different, (\d+) max raw units, (\d+) different edges", log)
    assert sample and int(sample[1]) == (cases if name=="harvest" else 3000000)
    second["platform_comparison"][name] = dict(zip(
        ["bands", "different", "max_raw", "edges_different"], map(int, sample.groups())))
    if name!="harvest":
        targeted = re.search(r"targeted (\d+) bands, (\d+) edges", log)
        assert targeted and int(targeted[1]) == 3000000 and int(targeted[2]) == 6000000
        second.setdefault("additional_native_release", {})[name] = {"bands": int(targeted[1]), "edges": int(targeted[2])}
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
shapes = third["exact-layout-shapes"]
assert shapes["passed"] == reference["passed"] and shapes["edge_calls"] > 0 and shapes["constructor_calls"] > 0
bypasses = json.loads(read("bypass.json"))
assert set(bypasses) == {"new", "free_inline_segments", "next_band_y"} and min(bypasses.values()) > 0
third["adapter_bypass_failed_tests"] = bypasses
gate = read("gate.log")
if gate.startswith("Skipped "):
    repository = {"command":"npm run check", "ran":False, "reason":gate.strip()}
else:
    assert "All checks passed" in gate
    repository = {"command":"npm run check", "ran":True, "groups_passed":len(re.findall("^Checking ",gate,re.M))}
evidence = {
    "crate": "exact-layout-shapes", "exact3_pin": os.environ["EXACT_PIN"],
    "compiler_pin": os.environ["SHAPE_PIN"], "host": platform.platform(),
    "rustc": read("rustc.log").strip(), "cargo": read("cargo.log").strip(),
    "compiler_sha256": hashlib.sha256(Path(os.environ["LASER"]).read_bytes()).hexdigest(),
    "libm_snapshot": Path("vendor/base/libm/SNAPSHOT").read_text().strip(),
    "library_sha256": hashlib.sha256((d / "library.lsrk").read_bytes()).hexdigest(),
    "unit_snapshot": Path("vendor/unit/SNAPSHOT").read_text().strip(),
    "command": "./check.sh", "rungs": {"1": first, "2": second, "3": third},
    "repository": repository,
    "files": {row["rust_path"]: int(row["rung"]) for row in rows},
}
Path("evidence.json").write_text(json.dumps(evidence, indent=2) + "\n")
print("Evidence written for", cases, "bands and", third["exact-layout-block"]["passed"], "dependent tests")
