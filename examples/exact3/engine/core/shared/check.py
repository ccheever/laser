"""Check the crate's published K (shared/*.lsrk): each module checks alone,
its tests pass on the three native arms and on wasm32, and Lean verifies
both targets. Writes evidence.json. `check.sh mutate [module...]` instead runs kmutate
over each module against its tests and writes the survivors to scratch."""
import hashlib, json, os, platform, subprocess, sys, tempfile
from pathlib import Path

here = Path(__file__).resolve().parent
laser = os.environ["LASER"]
out = Path(tempfile.mkdtemp(prefix="shared.", dir=os.environ["TMPDIR"]))
evidence = {"compiler_pin": os.environ.get("K_PIN") or os.environ.get("LASER_PIN"), "host": platform.platform(),
            "modules": {}}


def run(*args, cwd=out):
    print(" ".join(map(str, args)).replace(str(here), "$SHARED").replace(laser, "$LASER"), flush=True)
    p = subprocess.run(list(map(str, args)), cwd=cwd, text=True, capture_output=True)
    if p.returncode:
        print(p.stdout[-3000:], p.stderr[-3000:])
        p.check_returncode()
    return p.stdout


if sys.argv[1:2] == ["mutate"]:
    # Sweep only the modules named (those whose K changed), all when none:
    # 40 faults, two jobs, the module's own tests as the cheapest stage.
    failed = False
    named = [here / (m.removesuffix(".lsrk") + ".lsrk") for m in sys.argv[2:]]
    for module in named or sorted(here.glob("*.lsrk")):
        if module.stem.endswith("_tests"):
            continue
        survivors = out / (module.stem + ".tsv")
        cmd = f"{laser} test {module.stem}_tests.lsrk --target=native64"
        p = subprocess.run(["kmutate", module.name, "--root", ".", "--fast", cmd, "--run", cmd, "--max", "40",
                            "--jobs", "2", "--timeout", "120", "--out", survivors], cwd=here)
        print(module.name, "kmutate exit", p.returncode, survivors, flush=True)
        failed |= bool(p.returncode)
    sys.exit(int(failed))

for module in sorted(here.glob("*.lsrk")):
    if module.stem.endswith("_tests"):
        continue
    tests = here / (module.stem + "_tests.lsrk")
    entry = evidence["modules"][module.name] = {
        "sha256": hashlib.sha256(module.read_bytes()).hexdigest(),
        "tests_sha256": hashlib.sha256(tests.read_bytes()).hexdigest()}
    run(laser, "check", module)
    native = json.loads(run(laser, "test", tests, "--target=native64", "--json"))
    assert native["ok"] and native["arms"] == ["native-o3", "native-asan-ubsan", "pilot"] and not native["failed"]
    entry["native"] = {k: native[k] for k in ("arms", "passed", "failed")}
    entry["lean"] = {}
    for target in ["native64", "wasm32"]:
        v = json.loads(run(laser, "verify", tests, "--target=" + target, "--lean", "--json"))
        assert v["ok"] and v["lean_certify_ok"], target
        entry["lean"][target] = dict(approved=v["lean_approved_sites"],
                                     residual=v["lean_total_sites"] - v["lean_approved_sites"])
    run(laser, "build", tests, "--release", "--lean", "--target=wasm32", "-o", out / "replay.wasm")
    entry["wasm_tests"] = int(run("node", here.parent / "oracle/group.mjs").strip())
    assert entry["wasm_tests"] == native["passed"]
    print(module.name, entry, flush=True)
(here / "evidence.json").write_text(json.dumps(evidence, indent=2) + "\n")
