import json
import hashlib
import os
from pathlib import Path
import platform
import re
import csv
import shutil
import plan
import inventory
import compiler_guard
import native_report
from optimized import optimized
from adapter import bypass, overlay
from replay import SOURCES, assemble, inputs, replay
import subprocess
import sys

work = Path(os.environ["AT_WORK"]).resolve()
tree = work / "exact3"
laser = os.environ["LASER"]
native = os.environ.copy()
if native.get("AT_SDKROOT"):
    native["SDKROOT"] = native["AT_SDKROOT"]

def run(args, cwd=None, env=None, log=None):
    output = subprocess.run(args, text=True, cwd=cwd, env=env,
                            stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    if log:
        (work / log).write_text(output.stdout)
    if output.returncode:
        print(output.stdout[-4000:], flush=True)
        raise RuntimeError(f"{args[0]} returned {output.returncode}")
    return output.stdout

def harvest():
    run([sys.executable, "-B", "oracle/workspace.py"])
    cmd = ["cargo", "run", "--offline", "--locked", "-p", "exact-apple-tool", "--example", "at_reference"]
    with (work / "reference.log").open("w") as log, (work / "actual.jsonl").open("w") as out:
        result = subprocess.run(cmd, cwd=tree, stdout=out, stderr=log)
    if result.returncode:
        raise RuntimeError((work / "reference.log").read_text()[-3000:])
    if (work / "actual.jsonl").read_bytes() != Path("oracle/vectors.jsonl").read_bytes():
        raise RuntimeError("Rust results differ from committed oracle/vectors.jsonl")
    return " ".join(cmd)

def compare_generated():
    command, binary = optimized("generated")
    counts = json.loads(run([binary], cwd=tree))
    if min(counts["individual"], counts["plans"]) < 1_000_000:
        raise RuntimeError(counts)
    print("Generated differential", counts, flush=True)
    (tree / "apple/tool/examples/at_generated.rs").unlink()
    return dict(command=command, **counts)

def compile_k(filename, *flags):
    args = [laser, "build", filename, "--release", "--lean", *flags]
    text = run(args, cwd=work, log=Path(filename).stem + ".log")
    numbers = re.search(r"LEAN (\d+)/(\d+)|(\d+)/(\d+) CheckIr sites approved by Lean", text)
    if not numbers:
        raise RuntimeError(text[:600])
    approved, sites = [int(n) for n in numbers.groups() if n]
    print(filename, approved, "approved,", sites - approved, "residual", flush=True)
    return dict(command="laser " + " ".join(args[1:]), approved=approved, residual=sites-approved)

def suite(filename, source, count):
    (work / filename).write_text(source)
    passed = native_report.run(work, native, filename, count, log=filename + ".log")
    print(filename, passed, "passed on all three arms", flush=True)
    return dict(command=native_report.command(filename), passed=passed)


def seeds(source, tests):
    # Exercise generated text, byte offsets and scan order, in addition to
    # the scalar sites discovered by kmutate. A compiler error is no kill.
    changes = {
        "event": ("event==34", "event==35"),
        "order": ("events[i]", "events[0]"),
        "header": ("exact_gesture_step_pointer", "exact_gesture_step_other"),
        "pan": ("target.target.generation == generation", "target.target.generation != generation"),
        "shown": ("runPosted(shown: true)", "runPosted(shown: false)"),
        "direct": ("exact_session_text(session, &t, $0", "exact_session_none(session, &t, $0"),
        "date": ("SceneDatePicker", "BadDatePicker"),
        "editor": ("GrowingTextArea", "ShrinkingTextArea"),
        "capacity": ("end>as_i64", "end>=as_i64"),
    }
    failures = {}
    for name, (old, new) in changes.items():
        mutant = source.replace(old, new, 1)
        if mutant == source:
            raise ValueError("missing site " + name)
        (work / "mutant.lsrk").write_text(mutant + "\n" + tests)
        failures[name] = native_report.run(work, native, "mutant.lsrk", seed="test_at_",
                                           log=f"seed-{name}.log")
    print("Assertions refused", len(failures), "explicit mutations", flush=True)
    return failures

def survey():
    from replay import DEPS
    state = Path("oracle/controls-sweeps.json")
    cached = json.loads(state.read_text()) if state.exists() else {}
    def entries(path):
        return list(csv.DictReader(path.read_text().splitlines(), delimiter="\t", quoting=csv.QUOTE_NONE))
    def key(row):
        return tuple(row[k] for k in ("file", "line", "was", "became"))
    expected = {key(r) for r in entries(Path("mutation-survivors.tsv")) if r["reason"]}
    sources = [Path("controls")/(name+".lsrk") for name in SOURCES]
    sources.extend(Path(dep) for dep in DEPS)
    sources.extend(Path("oracle")/dep for dep in ("replay.py","native_report.py","vectors.jsonl","mutants.sh"))
    pin = compiler_guard.identity()
    results = {}
    for unit in [*SOURCES, "plan"]:
        files = list(sources)
        if unit == "plan":
            files += [Path("controls/plan.lsrk"),Path("oracle/plan.py"),*sorted(Path("vendor/plan").rglob("*.lsrk"))]
        identity = dict(pin=pin,files={str(p):hashlib.sha256(p.read_bytes()).hexdigest() for p in files})
        previous = cached.get(unit,{})
        if previous.get("identity") != identity:
            print(run(["./oracle/mutants.sh",unit],log=unit+"-kmutate.log"),flush=True)
            compiler_guard.verify(pin)
            previous = dict(identity=identity,rows=entries(work/(unit+".tsv")))
        rows = previous["rows"]
        if not 0 < len(rows) <= 40 or any(r["file"] != "controls/"+unit+".lsrk" for r in rows):
            raise RuntimeError("invalid mutation matrix for " + unit)
        seen = set()
        refused = 0
        for row in rows:
            if row["result"] == "refused":
                refused += 1
            elif row["result"] == "SURVIVED" and key(row) in expected:
                seen.add(key(row))
            else:
                raise RuntimeError(row)
        if seen != expected.intersection(key(r) for r in rows):
            raise RuntimeError("stale mutation-survivors.tsv")
        cached[unit] = previous
        results[unit] = dict(attempted=len(rows), refused=refused, equivalent=len(rows)-refused)
    compiler_guard.verify(pin)
    state.write_text(json.dumps(cached,indent=2)+"\n")
    return results

def main():
    toolchain = compiler_guard.identity()
    mode = sys.argv[1:]
    if mode not in ([], ["build"], ["bench"], ["integrate"]):
        raise SystemExit("usage: ./check.sh [build|bench|integrate]")
    source = assemble(work)
    (work / "apple_tool.lsrk").write_text(source)
    library = compile_k("apple_tool.lsrk", "--static-lib", "libat.a", "--emit-abi", "abi")
    if mode == ["bench"]:
        from bench import bench
        bench()
        compiler_guard.verify(toolchain)
        return
    rows = inputs()
    tests = replay(rows)
    joined = plan.program()
    (work / "plan_join.lsrk").write_text(joined)
    table = compile_k("plan_join.lsrk")
    plan_count, plan_tests = plan.fixtures()
    module = suite("replay.lsrk", source + "\n" + tests, len(rows))
    plan_rows = suite("plan_replay.lsrk", joined + plan_tests, plan_count)
    (work / "plan_portable.lsrk").write_text(joined +
        plan_tests.replace("pub fn test_", "@export_abi\npub fn test_"))
    plan_wasm = compile_k("plan_portable.lsrk", "--target=wasm32", "-o", "plan_portable.wasm")
    print(run(["node", "oracle/wasm.js", str(work / "plan_portable.wasm"), str(plan_count)]), flush=True)
    (work / "portable.lsrk").write_text(source + "\n" +
                                      tests.replace("pub fn test_", "@export_abi\npub fn test_"))
    portable = compile_k("portable.lsrk", "--target=wasm32", "-o", "portable.wasm")
    print(run(["node", "oracle/wasm.js", str(work / "portable.wasm"), str(len(rows))]), flush=True)
    compiler_guard.verify(toolchain)
    if mode == ["build"]:
        return
    manifest = inventory.audit()
    cargo = harvest()
    print("Rust vectors match", len(rows), flush=True)
    generated = compare_generated()
    explicit = seeds(source, tests)
    results = survey()
    overlay.install()
    probe = bypass.check()
    hooks = overlay.test("exact-apple-tool", ["build::swift_hooks::"], "hooks.log")
    mac = overlay.test("exact-macos", [], "macos.log")
    integrated = [hooks, mac]
    if mode == ["integrate"]:
        # The excluded test explicitly calls kill(1, SIGTERM).
        if platform.system() == "Darwin":
            integrated.extend([
                overlay.test("exact-session-ios", [], "ios.log"),
                overlay.test("exact-apple-tool", [], "date.log", ("--test", "date_picker")),
                overlay.test("exact-macos", [], "macos-all.log", ("--no-fail-fast",))
            ])
        else:
            print("Not run on this host: exact-session-ios SDK, date_picker, exact-macos AppKit")
        integrated.extend([
            overlay.test("exact-apple-tool", ["--skip",
                "terminating_an_exited_process_is_done_and_a_refused_signal_is_not"], "library.log")
        ])
    evidence = dict(
        exact3_pin=os.environ["EXACT3_PIN"], **toolchain,
        rustc=run(["rustc", "--version"]).strip(), host=platform.platform(),
        invocation=" ".join(["./check.sh", *mode]), inventory=manifest,
        rung1=dict(library=library, joined_plan=table, wasm_with_assertions=portable, plan_wasm=plan_wasm),
        rung2=dict(commands=[cargo, "cmp actual.jsonl oracle/vectors.jsonl",
                             "node oracle/wasm.js plan_portable.wasm " + str(plan_count),
                             "node oracle/wasm.js portable.wasm " + str(len(rows)),
                             native_report.command("mutant.lsrk") + " (one per explicit seed)", "./oracle/mutants.sh"],
                   vectors=len(rows), generated=generated, native=module, borrowed_and_materialized=plan_rows,
                   wasm_passed=len(rows), plan_wasm_passed=plan_count, explicit_failures=explicit, kmutate=results),
        rung3=dict(claimed=False, adapter_probe=probe, adapter_build="oracle/adapter/overlay.py install()",
                   results=integrated))
    report = "integration.json" if mode == ["integrate"] else "evidence.json"
    compiler_guard.verify(toolchain)
    Path(report).write_text(json.dumps(evidence, indent=2) + "\n")
    if any(row["exit"] or not row["passed"] for row in integrated):
        raise SystemExit(1)

if __name__ == '__main__':
    main()
