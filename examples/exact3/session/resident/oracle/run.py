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
assert mode in ("all", "bench", "replay", "k-only", "proof", "sample")
version = subprocess.check_output([laser, "--version"], text=True)
compiler = next(word[4:] for word in version.split() if word.startswith("git="))
assert compiler == os.environ["K_PIN"], version
report = dict(host=platform.platform(), compiler_pin=compiler,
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
    shutil.copyfile(shared / "shared/engine_registry.lsrk", dest / "engine_registry.lsrk")
    imports = {}
    snapshot = max((shared.parent/"base/snapshot").glob("[0-9][0-9][0-9]"))
    for f in Path("vendor/base").glob("*.lsrk"):
        assert f.read_bytes() == (snapshot/f.name).read_bytes(), f
        print(f.name, "matches base", snapshot.name, flush=True)
        shutil.copyfile(f, dest/f.name)
    condition = Path("vendor/waits/condition.lsrk").read_bytes()
    assert condition == (shared / "waits/condition.lsrk").read_bytes()
    (dest/"waits.lsrk").write_bytes(b'from "text.lsrk" import base_validate\n' + condition)
    body = []
    for path in [shared/"registry_join.lsrk", *Path("sources.order").read_text().split()]:
        for line in Path(path).read_text().splitlines():
            if line.startswith("from "):
                provider, names = line.split(" import ")
                imports.setdefault(provider.replace("vendor/base/", ""), {}).update(dict.fromkeys(names.split(", ")))
            else:
                body.append(line)
    head = [f"{file} import {', '.join(names)}" for file, names in imports.items()]
    # Only the standalone Rust bridge consumes raw checkpoint identifiers.
    api = Path("vendor/api/checkpoint.lsrk").read_bytes()
    assert api == (shared / "api/checkpoint.lsrk").read_bytes()
    return "\n".join(head + body) + "\n" + api.decode()


def build(source):
    (dest / "resident.lsrk").write_text(source)
    shutil.copyfile("tickets.lsrk",dest/"tickets.lsrk")
    run(laser, "build", "tickets.lsrk", "--owner", "SesResidentIndex", "--lean", "--release", "--emit-abi", ".", "--static-lib", "libtickets.a")
    for arch in ("native64", "wasm32"):
        data = json.loads(run(laser, "verify", "resident.lsrk", "--lean", "--target="+arch, "--json").stdout)
        assert data["ok"] and data["lean_certify_ok"]
        approved = data["lean_approved_sites"]
        report[phase][arch] = dict(approved=approved, residual=data["lean_total_sites"]-approved)
    run(laser, "build", "resident.lsrk", "--lean", "--release", "--emit-abi", ".", "--static-lib", "libresident.a")
    run(laser, "build", "resident.lsrk", "--lean", "--release", "--target=wasm32", "-o", "resident.wasm")


def test(source, tests):
    (dest / "suite.lsrk").write_text(source + tests)
    p = run(laser, "test", "suite.lsrk", "--json", "--pilot-fuel", "300000000")
    v = json.loads(p.stdout)
    assert v["ok"] and v["passed"] == tests.count("pub fn test_") > 0
    assert len(v["entries"]) == 1 and v["entries"][0]["status"] == "complete"
    assert set(v["arms"]) == {"native-o3", "native-asan-ubsan", "pilot"}
    report[phase].update(passed=v["passed"], arms=v["arms"])
    print(v["passed"], "passed on", *v["arms"], flush=True)


def main():
    global phase
    source = stage()
    from integrity import verify_sweeps
    report["sweeps"] = verify_sweeps(compiler)
    if mode == "replay":
        test(source, replay())
        return
    build(source)
    if mode == "bench":
        from timing import measure
        phase = "bench"
        report.setdefault("bench", {}).update(measure(run, dest))
        Path("bench.json").write_text(json.dumps(report, indent=2)+"\n")
        return
    phase = "rung2"
    vectors = Path("oracle/vectors.jsonl").read_bytes()
    if mode in ("all", "proof"):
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
    from generated import generated, owner_probes
    report[phase]["owner_skips_rejected"] = owner_probes(run, dest)
    report[phase]["generated"] = generated(run, dest, 2048 if mode=="sample" else 1_000_000)
    if mode=="sample":
        return
    from seeded import compile_cases
    cases = compile_cases(source, tests, dest, laser, run)
    report[phase]["rejected"] = Path("oracle/seeds.tsv").read_text().splitlines()
    report[phase]["seed_cases"] = cases
    print("Rejected",len(cases),"seeded faults including J",flush=True)
    from adapter.install import overlay
    from adapter.probe import probe
    from adapter.witness import entries, verify_fallbacks
    mapped = overlay((tree/"session/src/state.rs").read_text())
    bindings = entries(mapped)
    report[phase]["fallbacks_refused"] = verify_fallbacks(mapped)
    report[phase]["skips_rejected"] = probe(dest, bindings, run)
    (dest/"proof.json").write_text(json.dumps(report, indent=2)+"\n")
    if mode == "proof":
        return
    from adapter import suite
    from results import finalize
    os.environ["TMPDIR"] = str(target.parent)
    for phase in ("stock", "rung3"):
        suite(tree, dest, run, report.setdefault(phase, {}), phase=="stock")
    expected = set(bindings) | {"tickets."+name for name in report["rung2"]["owner_skips_rejected"]}
    from adapter.cargo_controls import controls
    from adapter.replay_cases import replay_cases
    replay_cases(tree, dest, run, report[phase])
    controls(tree, dest, run, report[phase], expected, cases)
    # The independent function probes must never supply a missing integration hit.
    hits = set(report[phase]["reached_in_cargo"])
    assert hits == expected, (hits-expected,expected-hits)
    finalize(dest, report)


if __name__ == "__main__":
    main()
