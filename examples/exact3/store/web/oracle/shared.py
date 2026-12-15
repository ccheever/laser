"""The published K records and functions in shared/, checked on their own.

Each module M.lsrk has its tests in M_tests.lsrk. Both targets run every
test, Lean verifies both targets, and kmutate seeds every fault it knows
into M.lsrk and requires the tests to refuse each one."""
import hashlib
import json
import os
from pathlib import Path
import re
import shlex
import subprocess as sp
import sys

here = Path(__file__).resolve().parent.parent
shared = here / "shared"
lane = Path(os.environ["LANE_ROOT"])
laser = os.environ["LASER"]
out = lane / "scratch" / ("shared-" + os.environ["K_PIN"][:8])
out.mkdir(parents=True, exist_ok=True)
proof = {"compiler_pin": os.environ["K_PIN"], "modules": {}}


def run(cmds, *args, cwd=shared):
    cmd = shlex.join(list(map(str, args))).replace(laser, "$LASER").replace(str(lane), "$LANE_ROOT")
    cmds.append(cmd)
    p = sp.run(args, text=True, capture_output=True, cwd=cwd)
    if p.returncode:
        raise RuntimeError(cmd + "\n" + p.stderr + p.stdout)
    return p.stdout


def check(module):
    tests = module + "_tests.lsrk"
    cmds = []
    text = (shared / (module + ".lsrk")).read_text()
    info = {"sha256": hashlib.sha256(text.encode()).hexdigest(), "commands": cmds}
    count = len(re.findall(r"(?m)^pub fn test_sw_\w+\(\) -> bool:", (shared / tests).read_text()))
    result = json.loads(run(cmds, laser, "test", tests, "--json"))
    assert result["ok"] and result["passed"] == count > 0, result
    assert set(result["arms"]) == {"native-o3", "native-asan-ubsan", "pilot"}
    info.update(tests=count, arms=result["arms"])
    for target in ["native64", "wasm32"]:
        for name in [module + ".lsrk", tests]:
            p = json.loads(run(cmds, laser, "verify", name, "--lean", "--target=" + target, "--json"))
            assert p["ok"] and p["lean_certify_ok"], p
            info.setdefault("lean", {}).setdefault(target, {})[name] = dict(
                approved=p["lean_approved_sites"], total=p["lean_total_sites"],
                functions=p["total_fns"], fully_discharged=p["verified_fns"])
    wasm = out / (module + ".wasm")
    run(cmds, laser, "build", tests, "--target=wasm32", "--release", "--lean", "-o", wasm)
    passed = int(run(cmds, "node", here / "oracle/wasm.js", wasm))
    assert passed == count, (passed, count)
    info["wasm32_passed"] = passed
    sweep = run(cmds, "kmutate", module + ".lsrk", "--run", laser + " test " + tests,
                "--max", "100000", "--jobs", "2", "--out", out / (module + "_mutations.tsv"))
    seeded, refused, timed, survived = map(int, re.search(
        r"(\d+) seeded, (\d+) refused, (\d+) timed out, (\d+) SURVIVED", sweep).groups())
    assert survived == 0 and timed == 0 and seeded == refused > 0, sweep
    info["kmutate"] = dict(seeded=seeded, refused=refused)
    proof["modules"][module] = info
    print(module, "tests", count, "wasm", passed, "faults refused", refused, flush=True)


modules = sys.argv[1:] or sorted(p.stem[:-6] for p in shared.glob("*_tests.lsrk"))
for module in modules:
    check(module)
if not sys.argv[1:]:
    (shared / "evidence.json").write_text(json.dumps(proof, indent=2) + "\n")
