"""The laws group: exact-core's turn laws (tests/turn_laws.rs with its
generator, host reader and seeded defects) and its dependency gate
(tests/dep_gate.rs) are Rust tests. They stay the oracle and run unmodified,
here with every group's K adapter applied to one scratch tree over the
production join of all the crate's K, so each law holds with K owning the
state of every group at once.

Steps, each recorded in evidence.json:
1. a scratch copy of the tree, each group's oracle/adapter/setup.py applied
   in GROUPS.tsv order, the crate's tests and the dependents untouched;
2. the production join, verified with Lean and built with its native ABI,
   linked instrumented so each K function's calls are counted;
3. the unmodified tests of exact-core (the laws among them), the SDUI host,
   exact-core-plan (`hello`), exact-core-layout (`fresh`) and
   exact-core-engine (its library and every test target but `contract`,
   which does not compile on the unmodified tree);
4. the audit: the turn laws and the dependency gate passed, and every K
   function each group's own check requires of exact-core ran here;
5. one seeded mutation of each group's K (the first of its seeds.tsv that
   the join holds once), rebuilt into the tree: whether the turn laws refuse
   it. A law suite need not reach every group, so a mutation it lets pass
   is recorded, not failed."""
import contextlib, csv, fcntl, hashlib, importlib.util, json, os, platform, re, shutil, subprocess, sys, tempfile
from pathlib import Path

src = Path(os.environ["CORE"]).resolve()
sys.path.insert(0, str(src / "oracle"))
from join import groups, join, production, sources  # noqa: E402

folder = src / "laws"
laser = os.environ["LASER"]
rust = Path(os.environ["RUST_TREE"]).resolve()
tmp = Path(os.environ["TMPDIR"])
out = Path(tempfile.mkdtemp(prefix="laws.", dir=tmp))
print(out, flush=True)
os.chdir(out)


def digest(p):
    return hashlib.sha256(Path(p).read_bytes()).hexdigest()


evidence = {
    "group": "laws", "compiler_pin": os.environ.get("K_PIN") or os.environ["LASER_PIN"],
    "exact3_pin": os.environ["EXACT3_PIN"], "host": platform.platform(),
    "rust": subprocess.check_output(["rustc", "--version"], text=True).strip(),
    "coverage_sha256": digest(folder / "coverage.csv"), "rungs": {"1": [], "2": [], "3": []},
    "vectors": {}, "native_only": [],
}


def show(args):
    cmd = " ".join(map(str, args))
    for path, name in [(src, "$CORE"), (rust, "$RUST_TREE"), (out, "$OUT"), (laser, "$LASER")]:
        cmd = cmd.replace(str(path), name)
    return cmd


def run(*args, rung=3, cwd=None, env=None, log=None, allow=False):
    cmd = show(args)
    print(cmd, flush=True)
    with (open(log, "w") if log else contextlib.nullcontext()) as sink:
        p = subprocess.run(list(map(str, args)), cwd=cwd or out, env=env, text=True,
                           stdout=sink if log else subprocess.PIPE,
                           stderr=subprocess.STDOUT if log else None)
    evidence["rungs"][str(rung)].append(dict(command=cmd, exit=p.returncode))
    if p.returncode and not allow:
        if log:
            print(Path(log).read_text()[-4000:])
        else:
            print((p.stdout or "")[-4000:])
        p.check_returncode()
    return p


# 1. One tree with every group's adapter.
shutil.copytree(rust, "workspace", symlinks=True)
applied = []
for name in groups():
    setup = src / name / "oracle/adapter/setup.py"
    if name != "lead" and setup.is_file():
        run("python3", setup, rung=3)
        applied.append(name)
for d in ["engine/core/tests", "engine/core-plan", "engine/core-layout", "engine/core-engine", "sdui/host"]:
    run("diff", "-qr", "workspace/" + d, rust / d)
evidence["adapters"] = applied

# 2. The production join, verified and built instrumented.
files = production()
Path("unit.lsrk").write_text(join(files))
evidence["source"] = dict(files=files, sha256=digest("unit.lsrk"))
v = json.loads(run(laser, "verify", "unit.lsrk", "--target=native64", "--lean", "--json", rung=1).stdout)
assert v["ok"] and v["lean_certify_ok"]
evidence["lean"] = {"production": dict(approved=v["lean_approved_sites"],
                                       residual=v["lean_total_sites"] - v["lean_approved_sites"])}
run(laser, "build", "unit.lsrk", "--release", "--lean", "--target=native64", "--emit-abi", "native", rung=1)
compiler = subprocess.check_output(["rustup", "which", "rustc"], text=True, cwd=rust).strip()


def bridge(at, instrument):
    """Compile native/unit.c in `at` into libcore_k.rlib there."""
    flags = ["-fprofile-instr-generate"] if instrument else []
    run("clang", "-std=c11", "-O3", "-ffp-contract=off", *flags, "-c", "native/unit.c", "-o", "unit.o", cwd=at)
    run("clang", "-r", "-nostdlib", *flags, "unit.o", "-o", "bridge.o", cwd=at)
    (at / "libbridge.a").unlink(missing_ok=True)
    run("ar", "rcs", "libbridge.a", "bridge.o", cwd=at)
    (at / "core_k.rs").write_text('#![no_std]\ninclude!("native/unit.rs");\n')
    run(compiler, "--edition", "2021", "--crate-name", "core_k", "--crate-type", "rlib", "-C", "opt-level=3",
        "-L", "native=.", "-l", "static=bridge", "core_k.rs", cwd=at)


bridge(out, True)
env = dict(os.environ, BRIDGE=str(out), CORE_RUSTC=compiler, RUSTC=str(src / "oracle/adapter/rustc.sh"),
           RUSTDOCFLAGS=f"-Ldependency={out} --extern core_k={out}/libcore_k.rlib",
           CARGO_TARGET_DIR=str(tmp / "laws-target"), CARGO_PROFILE_DEV_DEBUG="0")
profdata = ["llvm-profdata"] if shutil.which("llvm-profdata") else ["xcrun", "llvm-profdata"]

# 3. The unmodified tests.
engine_tests = [t.stem for t in sorted((rust / "engine/core-engine/tests").glob("*.rs")) if t.stem != "contract"]
suites = {
    "exact-core": [],
    "exact-sdui-host": [],
    "exact-core-plan": ["--test", "hello"],
    "exact-core-layout": ["--test", "fresh"],
    "exact-core-engine": ["--lib", *[a for t in engine_tests for a in ("--test", t)]],
}
results = evidence["integration"] = {}
lock = (tmp / "adapter.lock").open("a")
fcntl.flock(lock, fcntl.LOCK_EX)
for package, extra in suites.items():
    for old in out.glob(package + "-*.profraw"):
        old.unlink()
    run_env = dict(env, LLVM_PROFILE_FILE=str(out / (package + "-%p.profraw")))
    args = ["cargo", "test", "--offline", "--locked", "--no-fail-fast", "-p", package, *extra]
    run(*args, cwd=out / "workspace", env=run_env, log=out / (package + ".log"))
    log = (out / (package + ".log")).read_text()
    rows = re.findall(r"test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored;", log)
    passed, failed, ignored = map(sum, zip(*(map(int, r) for r in rows)))
    assert passed and not failed, package
    run(*profdata, "merge", *sorted(out.glob(package + "-*.profraw")), "-o", out / (package + ".profdata"))
    counts = run(*profdata, "show", "--all-functions", "--counts", out / (package + ".profdata")).stdout
    calls = {k: int(n) for k, n in re.findall(
        r"^  (?:unit\.c:)?(laser_core_\w+):\n    Hash: .*\n    Counters: .*\n    Function count: (\d+)", counts, re.M)
        if int(n)}
    results[package] = dict(command=show(args), passed=passed, failed=failed, ignored=ignored, calls=calls)
    print(package, passed, "passed,", len(calls), "K functions called", flush=True)

# 4. The audit.
core_log = (out / "exact-core.log").read_text()
laws = {}
for target in ["turn_laws", "dep_gate"]:
    m = re.search(r"Running tests/" + target + r"\.rs .*\n(?:.*\n)*?test result: ok\. (\d+) passed; 0 failed", core_log)
    assert m and int(m[1]) > 0, target
    laws[target] = int(m[1])
# seeded.rs is compiled into the library's unit tests (src/lib.rs mod turn_laws).
seeded = re.findall(r"^test turn_laws::(\w+) \.\.\. ok$", core_log, re.M)
assert seeded, "seeded laws"
laws["seeded (lib)"] = len(seeded)
evidence["tests"] = dict(suite="exact-core tests/turn_laws.rs, tests/dep_gate.rs and the library's turn_laws module",
                         passed=sum(laws.values()), failed=0, by_target=laws, seeded=seeded)
missing = {}
for name in applied:
    spec = importlib.util.spec_from_file_location("harvest_" + name, src / name / "oracle/harvest.py")
    sys.path.insert(0, str(src / name / "oracle"))
    harvest = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(harvest)
    sys.path.pop(0)
    lost = [s for s in getattr(harvest, "required", []) if not results["exact-core"]["calls"].get("laser_" + s)]
    if lost:
        missing[name] = lost
assert not missing, missing
evidence["audit"] = "every K function each group's check requires of exact-core ran with all adapters applied"
fcntl.flock(lock, fcntl.LOCK_UN)

# 5. One seeded mutation per group, refused or not by the turn laws.
unit = Path("unit.lsrk").read_text()
mutant = out / "mutant"
evidence["mutations"] = []
evidence["mutations_not_refused"] = []
for name in applied:
    seeds = folder.parent / name / "oracle/seeds.tsv"
    if not seeds.is_file():
        continue
    with seeds.open() as f:
        pick = next(((k, b, a) for k, b, a in csv.reader(f, delimiter="\t") if unit.count(b) == 1), None)
    if not pick:
        continue
    key, before, after = pick
    shutil.rmtree(mutant, ignore_errors=True)
    mutant.mkdir()
    (mutant / "unit.lsrk").write_text(unit.replace(before, after))
    run(laser, "build", "unit.lsrk", "--release", "--target=native64", "--emit-abi", "native", rung=2, cwd=mutant)
    bridge(mutant, False)
    # Cargo does not see the bridge the wrapper links: touch the crate so it relinks.
    os.utime(out / "workspace/engine/core/src/lib.rs")
    p = run("timeout", "1800", "cargo", "test", "--offline", "--locked", "-p", "exact-core", "--test", "turn_laws",
            rung=2, cwd=out / "workspace", env=dict(env, BRIDGE=str(mutant), LLVM_PROFILE_FILE=os.devnull),
            log=mutant / "turn_laws.log", allow=True)
    entry = [name, key, before, after]
    (evidence["mutations"] if p.returncode else evidence["mutations_not_refused"]).append(entry)
    print(name, "refused" if p.returncode else "not refused", repr(before), flush=True)
os.utime(out / "workspace/engine/core/src/lib.rs")
print("laws refused", len(evidence["mutations"]), "of", len(evidence["mutations"]) + len(evidence["mutations_not_refused"]))
evidence["integration_status"] = "passed"
(folder / "evidence.json").write_text(json.dumps(evidence, indent=2) + "\n")
