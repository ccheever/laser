"""Verify a standalone selection library, its native assertions and Wasm exports."""
import json
import os
from pathlib import Path
import link_tests
import platform
import re
import subprocess
import sys
from harvest import harvest
from replay import replay, rows, source, tests

root = Path.cwd().parent
sys.path.append(str(root / "oracle"))
from optimized import optimized
import compiler_guard
import native_report

work = Path(os.environ["AT_WORK"]).resolve()
folder = work / "selection"
laser = os.environ["LASER"]

def compile_k(name, extra):
    result = subprocess.run([laser, "build", name, "--release", "--lean", *extra], cwd=folder,
                            text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    (folder / (name + ".log")).write_text(result.stdout)
    if result.returncode:
        raise RuntimeError(result.stdout[:1200])
    match = re.search(r"LEAN (\d+)/(\d+)|(\d+)/(\d+) CheckIr sites approved by Lean", result.stdout)
    ok, total = [int(n) for n in match.groups() if n]
    return dict(command=" ".join(["laser", "build", name, "--release", "--lean", *extra]),
                approved=ok, residual=total-ok)

def generated():
    import wire_generation
    wire_generation.prepare(work / "exact3/apple/tool/examples")
    command, binary = optimized("generated", "selection", "selection")
    counts = json.loads(subprocess.check_output([binary], cwd=work / "exact3", text=True))
    if counts["composed_rosters"] < 1_000_000 or not 0 < counts["composed_errors"] < counts["composed_rosters"]:
        raise RuntimeError(counts)
    if counts["svg_limits"] != 6:
        raise RuntimeError(counts)
    if counts["rosters"] != 2197 or not 0 < counts["roster_errors"] < counts["rosters"]:
        raise RuntimeError(counts)
    if counts["role_cases"] < 1_000_000 or not all(0 < n < counts["role_cases"] for n in counts["role_hits"]):
        raise RuntimeError(counts)
    if min(counts["registries"],counts["registry_errors"]) < 1 or counts["registries"] + counts["registry_errors"] != 1_000_000:
        raise RuntimeError(counts)
    if counts["row_sets"] != 4608 or counts["link_plans"] < 1_000_000 or not 0 < counts["account_queries"] < counts["link_plans"]:
        raise RuntimeError(counts)
    if counts["plans"] < 1_000_000 or min(counts["literals"], counts["absent"], counts["canvas_errors"], counts["drawers"]) == 0:
        raise RuntimeError(counts)
    if not 0 < counts["unit_scales"] < counts["scale_inputs"] or counts["scale_inputs"] < 1_000_000:
        raise RuntimeError(counts)
    if counts["symbol_pages"] <= counts["plans"]:
        raise RuntimeError("no continuation")
    valid = counts["wire_successes"]
    if counts["wire_cases"] < 1_000_000 or len(valid)!=5 or not all(0 < n < counts["wire_cases"] for n in valid):
        raise RuntimeError(counts)
    print("Generated selection differential", counts, flush=True)
    return dict(command=command, **counts)

def main():
    toolchain = compiler_guard.identity()
    if sys.argv[1:] not in ([], ["build"], ["bench"], ["verify"]):
        raise SystemExit("usage: ./check.sh [build|bench|verify]")
    folder.mkdir(parents=True, exist_ok=True)
    link_tests.install_types(folder)
    program = source()
    data = rows()
    (folder / "selection.lsrk").write_text(program)
    native = compile_k("selection.lsrk", ["--static-lib", "libselection.a", "--emit-abi", "abi"])
    if sys.argv[1:] == ["bench"]:
        import bench
        bench.run(folder)
        compiler_guard.verify(toolchain)
        return
    count = replay(folder, program, data)
    portable = program + "\n" + tests(data).replace("pub fn test_", "@export_abi\npub fn test_")
    (folder / "selection_wasm.lsrk").write_text(portable)
    # The Caltrain and Shop fixtures materialize both complete tables
    # in one test. Their largest combined frame is 95,504 bytes.
    wasm = compile_k("selection_wasm.lsrk", ["--target=wasm32",
                      "--wasm-ld-arg=-zstack-size=131072", "-o", "selection.wasm"])
    subprocess.run(["node", root / "oracle/wasm.js", folder / "selection.wasm", str(count)], check=True)
    compiler_guard.verify(toolchain)
    if sys.argv[1:] == ["build"]:
        return
    cmd, actual = harvest(work, root)
    if actual.read_bytes() != Path("oracle/vectors.jsonl").read_bytes():
        raise RuntimeError("Rust selection vectors changed")
    comparison = generated()
    import loans
    import receipt
    import integration
    import cache
    import handoff
    sys.path.insert(0, str(Path("repro").resolve()))
    import host_inputs
    bounds = loans.check(folder)
    bounds["host_boundaries"] = host_inputs.run()
    previous = json.loads(Path("evidence.json").read_text())
    keys, focused, drawing, samples = cache.checked(folder, program, toolchain, previous)
    bounds["drawing_audit"] = drawing
    transfer = handoff.run(program, folder, toolchain, previous["rung2"].get("handoff", {}))
    linked = integration.run()
    receipt.finish(folder, toolchain, " ".join(["./check.sh", *sys.argv[1:]]), native, wasm, cmd,
                   comparison, focused, samples, bounds, linked, keys, transfer)


if __name__ == "__main__":
    main()
