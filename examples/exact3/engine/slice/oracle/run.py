"""Run in a lane-local copy. Never edit the Rust oracle."""
from pathlib import Path
import fcntl
import hashlib, json, os, platform, re, shlex, shutil, subprocess, sys

root = Path.cwd()
lane = Path(os.environ["LANE_ROOT"])
tmp = lane / "scratch"
workspace = tmp / "overlay"
laser = os.environ["LASER"]
pin = Path(os.environ["KPORT"])
crate = str(root.relative_to(lane / "laser/examples/exact3"))
package = "exact-" + crate.replace("/", "-")
module = root.name
dest = tmp / module
dest.mkdir(exist_ok=True)
src = dest / (module + ".lsrk")
ar = dest / "ar"
if not ar.exists():
    ar.symlink_to(shutil.which("llvm-ar"))
os.environ["PATH"] = f'{dest}:' + os.environ["PATH"]
report = dict(rust_pin=(pin/"exact3-pin").read_text().strip(),
              compiler_pin=(pin/"compiler-pin").read_text().strip(),
              host=platform.platform(), crate=package)
os.environ.pop("EXACT_WEB_EDIT_TIMING",None)
bench = sys.argv[1:] == ["bench"]
evidence = root / ("bench.json" if bench else "evidence.json")
phase = "setup"


def run(*args, check=True, cwd=root, **kwargs):
    group = report.setdefault(phase, {})
    group.setdefault("commands", []).append(shlex.join(map(str, args)).replace(laser, "$LASER")
        .replace(str(lane), "$LANE_ROOT"))
    p = subprocess.run(args, cwd=cwd, text=True, stdout=subprocess.PIPE,
                       stderr=subprocess.PIPE, **kwargs)
    if check and p.returncode:
        group["error"] = p.stdout + p.stderr
        raise RuntimeError((p.stdout+p.stderr)[-3000:])
    return p


def cargo(*args, **kw):
    return run("cargo", args[0], "--offline", "--locked", *args[1:], cwd=workspace, **kw)


def digest(data):
    return hashlib.sha256(data.encode()).hexdigest()


def reference(name):
    # An example inherits the package dependencies and the pinned lockfile.
    folder = workspace / crate / "examples"
    folder.mkdir(exist_ok=True)
    shutil.copyfile(f"oracle/{name}.rs", folder / f"lane_{module}.rs")
    return cargo("run", "-q", "--release", "-p", package, "--example", f"lane_{module}").stdout


def proof(path, target):
    v = json.loads(run(laser, "verify", path, "--lean", "--target="+target, "--json").stdout)
    assert v["ok"] and v["lean_certify_ok"]
    a = v["lean_approved_sites"]
    return dict(approved=a, residual=v["lean_total_sites"]-a)


def main():
    global phase
    # The three overlays borrow one Cargo workspace. Serialize restoration
    # as well as compilation so a dependent never sees an unrelated patch.
    lock = (tmp / "workspace.lock").open("a")
    fcntl.flock(lock, fcntl.LOCK_EX)
    if not workspace.exists():
        run("cp", "-cR", lane/"rust", workspace)
    raw = "\n".join(p.read_text() for p in sorted(root.glob("*.lsrk")))
    deps = "\n".join(re.sub(r"(?m)^from .*\n", "",p.read_text()) for p in sorted(root.glob("vendor/**/*.lsrk")))
    src.write_text(deps+"\n"+raw)
    report["sha256"] = digest(src.read_text())
    phase = "rung1"
    for target in ["native64","wasm32"]:
        verdict = proof(src,target)
        report[phase][target] = verdict
    run(laser, "build", src, "--lean", "--release", "--emit-abi", dest, "--static-lib",
        dest / f"lib{module}.a")
    os.environ["LANE_ABI"] = str(dest / f"{module}.rs")
    if bench:
        phase = "bench"
        example = workspace / crate / "examples"
        example.mkdir(exist_ok=True)
        shutil.copyfile("oracle/bench.rs",example/"lane_bench.rs")
        cargo("rustc", "--release", "-p", package, "--example", "lane_bench", "--",
              "-Lnative="+str(dest), "-lstatic="+module)
        exe = Path(os.environ["CARGO_TARGET_DIR"])/"release/examples/lane_bench"
        for side in ["rust","k","paired"]:
            p = run("/usr/bin/time","-l",exe,side)
            rss = int(re.search(r"(\d+)\s+maximum resident",p.stderr)[1])
            report[phase][side] = dict(max_rss_bytes=rss, samples=p.stdout.splitlines())
            print(side, rss, p.stdout)
        return
    phase = "rung2"
    data = reference("main")
    cases = data.count("pub fn test_")
    assert cases > 0
    (dest/"vectors.lsrk").write_text(data)
    frozen = Path("oracle/vectors.txt")
    assert frozen.read_text()==data, "Rust vectors changed"
    vectors=cases
    data=Path("oracle/replay.lsrk").read_text()+"\n"+data+"\n"+Path("oracle/private.lsrk").read_text()
    cases=data.count("pub fn test_")
    suite = dest/"suite.lsrk"
    suite.write_text(src.read_text()+"\n"+data)
    v = json.loads(run(laser, "test", suite, "--json").stdout)
    assert v["ok"] and v["passed"] == cases and set(v["arms"]) == {"native-o3","native-asan-ubsan","pilot"}
    group = report[phase]
    group.update(vectors=vectors, private=cases-vectors, vectors_sha256=digest(frozen.read_text()), arms=v["arms"], rejected=[])
    print(module, cases, "passed", flush=True)
    for row in Path("oracle/mutations.tsv").read_text().splitlines():
        old,new = row.split("\t")
        assert old in raw, old
        mut = dest/"mut.lsrk"
        mut.write_text(deps+"\n"+raw.replace(old, new, 1)+"\n"+data)
        p = run(laser, "test", mut, "--json", check=False)
        if not p.returncode or not json.loads(p.stdout)["failed"]:
            raise RuntimeError(row+" survived "+p.stdout)
        group["rejected"].append([old, new])
    phase = "wasm"
    wasm = dest/"suite.wasm"
    run(laser, "build", suite, "--target=wasm32", "--release", "--lean", "-o", wasm)
    count = int(run("node", "oracle/wasm.js", wasm).stdout.split()[-1])
    assert count == cases
    report[phase]["passed"] = count
    print("Wasm", count, "mutations", len(group["rejected"]))
    phase="integration"
    from adapter.integrate import integrate
    report[phase]={}
    integrate(cargo,workspace,lane,crate,dest,report[phase])


try:
    main()
finally:
    evidence.write_text(json.dumps(report, indent=2)+"\n")
