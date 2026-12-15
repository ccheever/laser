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
from matrix import sweep
from replay import replay, rows, source, tests

root = Path.cwd().parent
sys.path.append(str(root / "oracle"))
from optimized import optimized
import compiler_guard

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
    command, binary = optimized("generated", "selection", "selection")
    counts = json.loads(subprocess.check_output([binary], cwd=work / "exact3", text=True))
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
    print("Generated selection differential", counts, flush=True)
    return dict(command=command, **counts)

def mutations(program, data):
    changes = {"timer":"timer_count!=0", "list":"kind==4", "reports":"events[i]==65",
               "submit":"event: 6", "input":"event: 37", "change":"event: 1",
               "edges":"id>=43", "field":"kind: 5", "node":"nodes[at]==5"}
    counts = {}
    env = os.environ.copy()
    if env.get("AT_SDKROOT"):
        env["SDKROOT"] = env["AT_SDKROOT"]
    for name, fragment in changes.items():
        changed = re.sub(r"\d+$", lambda m: str(int(m[0])+1), fragment)
        if fragment not in program:
            raise ValueError(fragment)
        (folder / "seed.lsrk").write_text(program.replace(fragment, changed, 1) + "\n" + tests(data))
        result = subprocess.run([laser, "test", "seed.lsrk"], cwd=folder, env=env,
                                text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        (folder / f"seed-{name}.log").write_text(result.stdout)
        counts[name] = result.stdout.count("FAIL test_at_selection_")
        if not result.returncode or not counts[name]:
            raise RuntimeError(f"seed {name} " + result.stdout[:560])
    return counts

def main():
    toolchain = compiler_guard.identity()
    if sys.argv[1:] not in ([], ["build"]):
        raise SystemExit("usage: ./check.sh [build]")
    folder.mkdir(parents=True, exist_ok=True)
    link_tests.install_types(folder)
    program = source()
    data = rows()
    (folder / "selection.lsrk").write_text(program)
    native = compile_k("selection.lsrk", ["--static-lib", "libselection.a", "--emit-abi", "abi"])
    count = replay(folder, program, data)
    portable = program + "\n" + tests(data).replace("pub fn test_", "@export_abi\npub fn test_")
    (folder / "selection_wasm.lsrk").write_text(portable)
    # The Caltrain and Shop fixtures materialize both complete tables
    # in one test. Their largest combined frame is 95,504 bytes.
    wasm = compile_k("selection_wasm.lsrk", ["--target=wasm32",
                      "--wasm-ld-arg=-zstack-size=131072", "-o", "selection.wasm"])
    subprocess.run(["node", root / "oracle/wasm.js", folder / "selection.wasm", str(count)], check=True)
    compiler_guard.verify(toolchain)
    if sys.argv[1:]:
        return
    cmd, actual = harvest(work, root)
    if actual.read_bytes() != Path("oracle/vectors.jsonl").read_bytes():
        raise RuntimeError("Rust selection vectors changed")
    comparison = generated()
    faults = mutations(program, data)
    matrix = sweep()
    compiler_guard.verify(toolchain)
    evidence = dict(exact3_pin=os.environ["EXACT3_PIN"], **toolchain,
        rustc=subprocess.check_output(["rustc","--version"], text=True).strip(), host=platform.platform(),
        rung1=dict(library=native, wasm_tests=wasm), rung2=dict(commands=[cmd,
            "cmp actual.jsonl oracle/vectors.jsonl", "laser test selection_test.lsrk",
            "node ../oracle/wasm.js selection.wasm " + str(count), "laser test seed.lsrk", "python3 -B oracle/matrix.py"],
            vectors=len(data), private_checks=count-len(data), native=count, wasm=count, refused=faults, kmutate=matrix, generated=comparison), rung3=dict(claimed=False))
    Path("evidence.json").write_text(json.dumps(evidence, indent=2) + "\n")
    print("Selection vectors", count, "rejected mutations", len(faults))

if __name__ == "__main__":
    main()
