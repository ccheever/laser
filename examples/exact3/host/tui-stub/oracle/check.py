"""Rebuild the reload archive, replay stock answers and challenge the adapter."""
import json
import os
from pathlib import Path
from laser_test import report as test_report
import platform
import re
import shutil
import subprocess
import sys

import audit
import groups
from faults import FAULTS
from sources import MODULES, implementation, focused, production, read, suite

env = os.environ
laser = env["LASER"]
tmp = Path(env["TMPDIR"])
target = Path(env["CARGO_TARGET_DIR"])
vectors = Path("oracle/vectors.txt")
mode = sys.argv[1] if len(sys.argv) > 1 else "check"
data = dict(compiler=env["K_PIN"], rust=env["EXACT3_PIN"], host=platform.platform(), commands=[])


def run(*args, cwd=None, fault=None):
    label = " ".join(map(str, args)).replace(laser, "laser").replace(str(tmp), "$TMPDIR")
    label = label.replace(str(target), "$CARGO_TARGET_DIR")
    print(label, flush=True)
    p = subprocess.run(args, cwd=cwd, text=True, capture_output=True)
    record = dict(command=label, exit=p.returncode)
    if cwd:
        record["cwd"] = str(cwd).replace(str(target), "$CARGO_TARGET_DIR")
    data["commands"].append(record)
    output = p.stdout + p.stderr
    if fault:
        record.update(mutation=fault, expected="test failure")
        if p.returncode == 1 and test_report(p.stdout, args[2], negative=True):
            return
    elif p.returncode == 0:
        return p.stdout
    (tmp / "failure.log").write_text(label + "\n" + output)
    print(output[-3000:])
    raise RuntimeError(label)


def cargo(verb, *args):
    return run("cargo", verb, "--locked", "--offline", "-p", "exact-tui-stub", *args, cwd=work)


def test(answers):
    path = tmp / "cases.lsrk"
    path.write_text(production() + suite() + answers)
    r = test_report(run(laser, "test", path, "--json"), path)
    assert r["ok"] and r["passed"] > 0 and not r["failed"]
    assert set(r["arms"]) == {"native-o3", "native-asan-ubsan", "pilot"}
    assert r["fuel_exhausted"] == 0
    return dict(tests_per_arm=r["passed"], arms=r["arms"], pilot_fuel=r["pilot_fuel"],
                fuel_exhausted=r["fuel_exhausted"])


def vendors():
    snap = max(p for p in Path("../../base/snapshot").iterdir() if p.name.isdigit())
    result = {}
    for path in sorted(Path("vendor").rglob("*.lsrk")):
        name = path.relative_to("vendor")
        original = Path("../..") / name
        if name.parts[0] == "base":
            original = snap / path.name
            print(f"{path} = snapshot {snap.name}")
        assert path.read_bytes() == original.read_bytes(), path
        result[str(name)] = str(original)
    run("rustc", "--edition=2024", "oracle/unicode.rs", "-O", "-o", tmp / "unicode")
    table = run(tmp / "unicode")
    debug = read("vendor/plan/kernel-helpers/debug.lsrk")
    assert table == re.search(r'KH_ESCAPES: Slice\[u8\]=b"([^"]+)"', debug)[1]
    return dict(sources=result, debug_toggles=len(table) // 16)


def build_archive():
    shutil.copyfile("reload/hot.lsrk", tmp / "hot.lsrk")
    run(laser, "check", tmp / "hot.lsrk")
    src = tmp / "tui.lsrk"
    src.write_text(production())
    build = json.loads(run(laser, "build", src, "--release", "--lean", "--emit-abi", tmp,
                           "--static-lib", tmp / "libtui.a", "--json"))
    assert build["ok"] and build["verification_mode"] == "lean4"
    approved = build["lean_approved"]
    return dict(approved=approved, residual=build["lean_total"] - approved)


def challenge(answers):
    mutant = tmp / "mutant.lsrk"
    from refusals import verify
    counts = {}
    for name in MODULES:
        path = implementation(name)
        prior, tests = focused(name, answers)
        edits = [(old, new) for module, old, new in FAULTS if module == name]

        def run_fault(program, old, new):
            mutant.write_text(program)
            run(laser, "test", mutant, "--json",
                fault=dict(path=str(path), before=old, after=new))

        counts[name] = verify(data, path, prior, tests, edits,
                              ("oracle/check.py", "oracle/sources.py", "oracle/faults.py"),
                              run_fault)
    assert sum(counts.values()) == len(FAULTS)
    return counts


def parse_generated():
    env["TUI_ABI"] = str(tmp / "tui.rs")
    src = crate / "examples/generated.rs"
    src.write_text(read("oracle/generated.rs", "surface/oracle/generated.rs", "surface/oracle/args.rs"))
    cargo("rustc", "--example", "generated", "--", "-Copt-level=3", "-L", tmp, "-lstatic=tui")
    total, invalid, refused, surface, args = map(int, run(target / "debug/examples/generated").split())
    assert args >= 1_000_000
    assert surface >= 1_000_000 and total >= 1_000_000 and 0 < invalid < total and 0 < refused < total
    src.unlink()
    return dict(generated_per_surface_option_and_signature=surface, generated_wire_strings=surface, generated_arg_decodes=args, generated_per_parser=total, invalid_utf8=invalid, overlay_errors=refused)


def test_names():
    output = cargo("test", "--tests", "--", "--test-threads=1")
    totals = re.findall(r"test result: ok\. (\d+) passed", output)
    names = re.findall(r"^test (\S+) \.\.\. ok$", output, re.M)
    assert names and len(names) == sum(map(int, totals)), output
    return sorted(names)


def integration(stock_answers):
    from integrate import install
    graph = json.loads(run("cargo", "metadata", "--offline", "--locked", "--no-deps",
                           "--format-version", "1", cwd=work))
    dependents = [p["name"] for p in graph["packages"]
                  if any(d["name"] == "exact-tui-stub" for d in p["dependencies"])]
    audit.start(tmp)
    stock = test_names()
    negative = audit.observe(tmp)
    expected = set(re.findall(r"^pub fn (tui_\w+)\(", read(tmp/"tui.rs"), re.M))
    joined = audit.instrument(tmp, "joined.rs")
    assert expected and expected <= joined
    import facade
    interface = facade.install(tmp, crate / "src/lib.rs")
    install(crate, tmp, data["groups"]["checked"])
    import reload_port
    reload_port.install(crate/"src/reload.rs")
    adapted = test_names()
    assert adapted == stock
    tests = audit.observe(tmp)
    audit.start(tmp)
    answers = cargo("run", "--quiet", "--example", "harvest")
    assert answers == stock_answers, "runtime differential failed"
    calls = audit.verify(expected, negative, tests & expected, audit.observe(tmp) & expected)
    calls["joined_tests"] = sorted(tests)
    calls["joined_exports"] = sorted(joined)
    for name in data["groups"]["checked"]:
        required = Path(name, "oracle/adapter/required")
        if required.exists():
            missing = set(required.read_text().split()) - tests
            assert not missing, missing
    runtime = reload_port.controls(tmp, target, stock_answers)
    bypass = audit.bypass(tmp, expected, stock_answers)
    import ownership
    helpers=ownership.helpers(tmp,target,cargo,run)
    return dict(claimed=False, runtime=runtime, facade=interface, helpers=helpers, dependents=dependents, stock=len(stock), adapter=len(adapted),
                names=stock, calls=calls, adapter_vectors=answers.count("if not tui_"), bypass=bypass)


shutil.copyfile("types.lsrk", tmp / "types.lsrk")
if mode == "replay":
    print(test(vectors.read_text()))
    sys.exit()

data["rustc"] = run("rustc", "--version").strip()
assert data["rustc"].startswith("rustc 1.100.1 ")
data["vendor"] = vendors()
data["shared_records"] = groups.imports(run, tmp, laser)
data["rung1"] = build_archive()
if mode == "k":
    print(data["rung1"], groups.joined(run, tmp, laser, production(), None))
    sys.exit()

from sandbox import work, crate, prepare, root

prepare()
if mode == "surface-bench":
    from surface_bench import measure
    measure(cargo,crate,tmp)
    sys.exit()
if mode == "bench":
    from bench import measure
    measure(cargo, crate, tmp)
    sys.exit()

stock_answers = cargo("run", "--quiet", "--example", "harvest")
shutil.copyfile(crate / "src/wake.rs", tmp / "wake.rs")
shutil.copyfile("oracle/wake.rs", tmp / "trace.rs")
run("rustc", "--edition=2024", tmp / "trace.rs", "-o", tmp / "trace")
trace = run(tmp / "trace")
answers = stock_answers + trace
if mode == "record":
    vectors.write_text(answers)
assert answers == vectors.read_text(), "oracle drift"

data["groups"] = groups.joined(run, tmp, laser, production(), root)
run("bash", "-c", 'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; . "$0"', "./shared/check.sh")
data["shared"]=json.loads(read("shared/evidence.json"))["suites"]
replay = test(answers)
wasm = tmp / "tui.wasm"
run(laser, "build", tmp / "cases.lsrk", "--release", "--lean", "--target=wasm32", "-o", wasm)
replay["wasm"] = int(run("node", "oracle/wasm.js", wasm))
assert replay["wasm"] == replay["tests_per_arm"]
counts = challenge(answers)
replay.update(vectors=answers.count("if not tui_"), wake_traces=trace.count("pub fn test_"),
              mutations_refused=sum(counts.values()), by_module=counts)
replay.update(parse_generated())
data["rung2"] = replay
data["rung3"] = integration(stock_answers)
Path("evidence.json").write_text(json.dumps(data, indent=2) + "\n")
print(data["rung1"], replay)
