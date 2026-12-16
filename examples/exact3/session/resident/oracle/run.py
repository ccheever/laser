"""Build the same joined resident graph for the audit and the session lead."""
import hashlib
import json
import os
from pathlib import Path
import platform
import shlex
import shutil
import subprocess
import sys

from render import replay
from stock import prepare, harvest

target = Path(os.environ["CARGO_TARGET_DIR"]).resolve()
dest = target / "resident"
dest.mkdir(exist_ok=True)
laser = os.environ["LASER"]
mode = sys.argv[1] if len(sys.argv) == 2 else "all"
assert mode in ("all", "bench", "replay", "k-only", "integrate")
report = dict(host=platform.platform(), compiler_pin=os.environ["K_PIN"],
              rust_pin=os.environ["EXACT3_PIN"],
              rustc=subprocess.check_output(["rustc", "--version"], text=True).strip())
phase = "rung1"


def run(*args, cwd=None, check=True, **kw):
    line = shlex.join(list(map(str, args))).replace(laser, "$LASER")
    for path, symbol in [(str(target), "$CARGO_TARGET_DIR"), (str(Path.cwd()), "$GROUP")]:
        line = line.replace(path, symbol)
    report.setdefault(phase, {}).setdefault("commands", []).append(line)
    p = subprocess.run(args, cwd=cwd or dest, capture_output=True, text=True, **kw)
    if p.returncode and check:
        print(p.stdout[-3000:], p.stderr[-4000:], file=sys.stderr)
        raise RuntimeError(line)
    return p


def stage():
    shared = Path(os.environ.get("RESIDENT_SESSION", "..")).resolve()
    shutil.copyfile(shared / "types.lsrk", dest / "types.lsrk")
    imports = {}
    snapshot = shared.parent / "base/snapshot/007"
    for f in Path("vendor/base").glob("*.lsrk"):
        assert f.read_bytes() == (snapshot/f.name).read_bytes(), f
        print(f.name, "matches base 007", flush=True)
        shutil.copyfile(f, dest/f.name)
    condition = Path("vendor/waits/condition.lsrk").read_bytes()
    assert condition == (shared / "waits/condition.lsrk").read_bytes()
    (dest/"waits.lsrk").write_bytes(b'from "text.lsrk" import base_validate\n' + condition)
    body = []
    for path in Path("sources.order").read_text().split():
        for line in Path(path).read_text().splitlines():
            if line.startswith("from "):
                provider, names = line.split(" import ")
                imports.setdefault(provider.replace("vendor/base/", ""), {}).update(dict.fromkeys(names.split(", ")))
            else:
                body.append(line)
    head = [f"{file} import {', '.join(names)}" for file, names in imports.items()]
    return "\n".join(head + body) + "\n"


def build(source):
    (dest / "resident.lsrk").write_text(source)
    for arch in ("native64", "wasm32"):
        data = json.loads(run(laser, "verify", "resident.lsrk", "--lean", "--target="+arch, "--json").stdout)
        assert data["ok"] and data["lean_certify_ok"]
        approved = data["lean_approved_sites"]
        report[phase][arch] = dict(approved=approved, residual=data["lean_total_sites"]-approved)
    run(laser, "build", "resident.lsrk", "--lean", "--release", "--emit-abi", ".", "--static-lib", "libresident.a")
    run(laser, "build", "resident.lsrk", "--lean", "--release", "--target=wasm32", "-o", "resident.wasm")


def test(source, tests, mutant=False):
    (dest / "suite.lsrk").write_text(source + tests)
    p = run(laser, "test", "suite.lsrk", "--json", "--pilot-fuel", "300000000", check=not mutant)
    v = json.loads(p.stdout)
    if mutant:
        assert p.returncode and v["failed"] > 0, v
        return
    assert v["ok"] and v["passed"] == tests.count("pub fn test_") > 0
    assert len(v["entries"]) == 1 and v["entries"][0]["status"] == "complete"
    assert set(v["arms"]) == {"native-o3", "native-asan-ubsan", "pilot"}
    report[phase].update(passed=v["passed"], arms=v["arms"])
    print(v["passed"], "passed on", *v["arms"], flush=True)


def main():
    global phase
    source = stage()
    if mode == "replay":
        test(source, replay())
        return
    build(source)
    if mode == "bench":
        from timing import measure
        phase = "bench"
        report["bench"] = measure(run, dest)
        Path("bench.json").write_text(json.dumps(report, indent=2)+"\n")
        return
    phase = "rung2"
    vectors = Path("oracle/vectors.jsonl").read_bytes()
    if mode == "all":
        tree = prepare(target)
        actual = harvest(tree, run)
        assert actual == vectors, "stock oracle changed"
        report[phase].update(matched=len(vectors.splitlines()), sha256=hashlib.sha256(vectors).hexdigest())
    tests = replay()
    test(source, tests)
    run(laser, "build", "suite.lsrk", "--lean", "--release", "--target=wasm32", "-o", "suite.wasm")
    n = int(run("node", Path("oracle/wasm.js").resolve(), "suite.wasm").stdout)
    assert n == report[phase]["passed"]
    report[phase]["wasm"] = n
    if mode == "k-only":
        print(report)
        return
    rejected = []
    for pair in Path("oracle/seeds.tsv").read_text().splitlines():
        old, new = pair.split("\t")
        assert old in source
        test(source.replace(old, new, 1), tests, True)
        rejected.append(pair)
    report[phase]["rejected"] = rejected
    print("Rejected", len(rejected), "mutations", flush=True)
    from adapter.install import overlay
    from adapter.probe import probe
    import re
    mapped = overlay((tree/"session/src/state.rs").read_text())
    entries = sorted(set(re.findall(r"resident_k::(ses_\w+)", mapped)))
    report[phase]["skips_rejected"] = probe(dest, entries, run)
    report["rung3"] = {"status": "pending"}
    Path("evidence.json").write_text(json.dumps(report, indent=2)+"\n")


if __name__ == "__main__":
    main()
