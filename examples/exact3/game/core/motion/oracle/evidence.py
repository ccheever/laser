"""Produce a receipt only for a complete run in a fresh output directory."""
import csv
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import subprocess
import shutil
import sys
from vectors import frames

here = Path(os.environ["here"])
pin = os.environ["compiler_pin"]
reference = "fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f"
for name, value in (("compiler-pin", pin), ("exact3-pin", reference)):
    path = Path(os.environ.get("KPORT", ".")) / name
    if path.exists():
        assert path.read_text().strip() == value, f"{name} changed during run"


def verify(target):
    v = json.loads(Path(target + ".json").read_text())
    assert v["ok"] and v["lean_certify_ok"] and v["verification_mode"] == "lean4"
    a, n = v["lean_approved_sites"], v["lean_total_sites"]
    assert n >= a > 0
    return dict(approved=a, total=n, residual=n-a)


def tests(name):
    data = Path(name + ".log").read_text()
    pairs = re.findall(r'3-arm parity test ([^:]+): (\d+)/(\d+) passed', data)
    assert pairs and all(a == b and int(a) > 0 for _, a, b in pairs)
    return {path: int(a) for path, a, _ in pairs}


def rust(package):
    log = Path(package + ".log").read_text()
    groups = re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored;', log)
    assert groups and 'test result: FAILED' not in log
    return dict(passed=sum(int(a) for a, _ in groups),
                ignored=sum(int(b) for _, b in groups), failed=0)


def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def version(binary):
    return subprocess.check_output([binary, "--version"], text=True).splitlines()[0]


assert digest(shutil.which(os.environ["LASER"])) == os.environ["compiler_sha256"], "LASER changed during run"
library = b''.join((here / p).read_bytes() for p in (here / "join").read_text().splitlines())
assert Path('motion.lsrk').read_bytes() == library
assert frames() == (here / "oracle/frames.csv").read_text()
assert Path("ranges.txt").read_bytes() == (here / "oracle/ranges.txt").read_bytes()
assert Path('generated.wgsl').read_bytes() == Path('sampling.wgsl').read_bytes()
counts = json.loads(Path("counts.json").read_text())
counts["phase"], counts["boundaries"] = map(int, re.search(
    r'(\d+) phase calls and (\d+) boundaries', Path("phases.log").read_text()).groups())
assert counts["refusals"] == 672
assert counts["boundaries"] == 6291426 and counts["phase"] == 90599
edges = Path("edges.log").read_text()
counts["frames"], counts["staged"], counts["running"] = map(int, re.search(
    r'(\d+) Wasm frames (\d+) staged (\d+) running', edges).groups())
binary, edits = map(int, re.search(r'(\d+) Wasm binary keys across (\d+) edits', edges).groups())
sampling = int(re.search(r'rejected (\d+) mutations', Path("mutations.log").read_text())[1])
keeper = int(re.search(r'rejected (\d+) keeper mutations', edges)[1])
assert str(counts["sample"]) in Path("wasm.log").read_text()
arms = {}
for group in ("replay", "phases", "bells", "structure", "edges"):
    arms.update(tests(group))
assert arms["bells.lsrk"] == len(list(Path().glob("bell_*.bin"))) == 9
assert arms["rotation.lsrk"] == 1 and arms["structure.lsrk"] == 5
assert len(arms) == 8 and sampling >= 27 and keeper >= 37
triples, nan, keys = map(int, re.search(
    r'(\d+) sampling triples, (\d+) NaN results, (\d+) binary keys',
    Path('generated.log').read_text()).groups())
assert triples == keys == 1_000_000 and nan > 0
with (here/'coverage.csv').open() as stream:
    rows = list(csv.DictReader(stream))
assert len(rows) == 6 and len({row["rust_path"] for row in rows}) == 6
for table in here.parents[2].rglob('coverage.csv'):
    if table == here/'coverage.csv':
        continue
    with table.open() as stream:
        assert not {r.get("rust_path") for r in csv.DictReader(stream)}.intersection(
            r["rust_path"] for r in rows), f"duplicate coverage in {table}"
for row in rows:
    path = Path(os.environ["RUST_TREE"]) / row["rust_path"]
    assert path.read_bytes().count(b"\n") == int(row["rust_lines"]), path
    assert row["status"] == {"src":"complete", "test":"replayed"}[row["kind"]]
    for source in row["k_paths"].split():
        assert (here.parent / source).is_file()
vectors = sorted([*Path().glob('*.bin'), Path('sampling.wgsl'), Path('ranges.txt')])
evidence = {
    "crate": "exact-game-core", "group": "motion", "entry": "./check.sh",
    "compiler_pin": pin, "compiler_sha256": digest(shutil.which(os.environ["LASER"])), "exact3_pin": reference, "library_sha256": digest("motion.lsrk"),
    "host": {"platform": platform.platform(), "rust": version("rustc"),
             "clang": version("clang"), "node": version("node"),
             "bun": None},
    "rungs": {
        "1": {
            "commands": [
                "compare math and data snapshots and run python3 ../../../base/refresh.py vendor/base",
                "laser build expand.lsrk --lean --release --target=wasm32 -o expand.wasm",
                "node oracle/expand.mjs and cmp generated sampling.lsrk",
                "laser verify motion.lsrk --lean --json --target={native64,wasm32}",
                "laser build motion.lsrk --lean --release --emit-abi abi --static-lib libmotion.a",
                "laser build motion.lsrk --lean --release --target=wasm32 -o motion.wasm",
            ],
            "native64": verify("native64"), "wasm32": verify("wasm32"),
            "wasm_bytes": Path("motion.wasm").stat().st_size,
        },
        "2": {
            "commands": [
                "source oracle/record.sh (cargo build --offline --locked -p exact-game-core and rustc harnesses)",
                "rustc oracle/differential.rs and run differential",
                "python3 oracle/audit.py compare", "python3 oracle/replay.py", "python3 oracle/phase.py", "python3 oracle/bells.py",
                "node oracle/wasm.mjs", "python3 oracle/mutate.py", "python3 oracle/audit.py structure",
                "python3 oracle/edges.py (shader, projections, node oracle/wakes.mjs, keeper mutations)",
                "laser test for each listed replay program",
            ],
            "arms": ["native-O3", "ASan/UBSan with forced checks", "Pilot"],
            "tests": arms, "total_tests": sum(arms.values()), "vectors": counts,
            "generated_native": dict(sampling_triples=triples, nan_by_class=nan, binary_keys=keys),
            "vector_sha256": {p.name: digest(p) for p in vectors},
            "wasm": dict(samples=counts["sample"], frames=counts["frames"],
                         binary_keys=binary, binary_edits=edits),
            "rejected_mutations": dict(sampling=sampling, deadlines=keeper),
        },
    },
}
if "--differential" not in sys.argv:
    evidence["host"]["bun"] = Path("bun-version").read_text().strip()
    assert Path("panic-probe/refusals.bin").read_bytes() == Path("refusals.bin").read_bytes()
    hits = json.loads(Path("hits.json").read_text())
    assert hits["rejected_substitutions"] == ["sampling", "deadlines"] and not hits["stock"]
    core = Path("exact-game-core.log").read_text()
    assert 'test every_test_file_is_registered ... ok' in core
    cases = {}
    for test in ("sampling", "track_deadline", "deadlines", "track_phase"):
        cases[test] = len(re.findall(r"^test "+test+r"::.* \.\.\. ok$", core, re.M))
        original = Path(os.environ["RUST_TREE"]) / "game/core/tests" / (test+".rs")
        assert cases[test] == original.read_text().count("#[test]"), test
    evidence["rungs"]["3"] = {
        "commands": ["bash oracle/adapter/test.sh",
                     "python3 oracle/adapter/hits.py instrument",
                     "cargo test --offline --locked -p exact-game-core",
                     "python3 oracle/adapter/probe.py",
                     "cargo test --offline --locked -p exact-game-clips"],
        "successful_native_calls": hits,
        "core": rust("exact-game-core"), "dependent": "exact-game-clips",
        "adapter_refusal_cases": counts["refusals"], "dependent_tests": rust("exact-game-clips"), "assigned_tests": cases,
        "scope": [row["rust_path"] for row in rows],
    }
Path("evidence.json").write_text(json.dumps(evidence, indent=2)+"\n")
print("Recorded", sum(arms.values()), "three-arm tests and", sampling+keeper, "refused mutations")
