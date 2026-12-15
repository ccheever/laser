import json
import os
from pathlib import Path
import platform
import re
import csv
import shutil
import plan
import inventory
import compiler_guard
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
    result = run([laser, "test", filename], cwd=work, env=native, log=filename + ".log")
    print(result, end="", flush=True)
    passed, total = map(int, re.search(r'(\d+)/(\d+) passed', result).groups())
    if passed != total or total != count or "3-arm parity" not in result:
        raise RuntimeError(result)
    return dict(command="laser test " + filename, passed=passed)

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
        result = subprocess.run([laser, "test", "mutant.lsrk"], cwd=work, env=native,
                                stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        (work / f"seed-{name}.log").write_text(result.stdout)
        failures[name] = result.stdout.count("FAIL test_at_")
        if not result.returncode or not failures[name]:
            raise RuntimeError(f"{name} seed did not fail an assertion\n{result.stdout[:800]}")
    print("Assertions refused", len(failures), "explicit mutations", flush=True)
    return failures

def survey():
    output = run(["./oracle/mutants.sh"], log="kmutate.log")
    print(output, flush=True)
    def entries(path):
        return list(csv.DictReader(path.read_text().splitlines(), delimiter="\t", quoting=csv.QUOTE_NONE))
    def key(row):
        return tuple(row[k] for k in ("file", "line", "was", "became"))
    expected = {key(r) for r in entries(Path("mutation-survivors.tsv")) if r["reason"]}
    seen = set()
    results = {}
    for unit in [*SOURCES, "plan"]:
        rows = entries(work / (unit + ".tsv"))
        if not rows or len(rows) >= 1000:
            raise RuntimeError("empty or truncated mutation matrix for " + unit)
        refused = 0
        for row in rows:
            if row["result"] == "refused":
                refused += 1
            elif row["result"] == "SURVIVED" and key(row) in expected:
                seen.add(key(row))
            else:
                raise RuntimeError(row)
        results[unit] = dict(attempted=len(rows), refused=refused, equivalent=len(rows)-refused)
    if seen != expected:
        raise RuntimeError("stale mutation-survivors.tsv")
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
                             "laser test mutant.lsrk (one per explicit seed)", "./oracle/mutants.sh"],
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
