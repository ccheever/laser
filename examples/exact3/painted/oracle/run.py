"""Build standalone K first. Run Cargo only in an isolated reference copy."""
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
import fcntl, tempfile
import hashlib, json, os, platform, re, shlex, shutil, subprocess, sys

root = Path.cwd()
crate = "painted"
package = "exact-" + crate.replace("/", "-")
module = Path(crate).name
target_dir = Path(os.environ.get("CARGO_TARGET_DIR") or tempfile.mkdtemp(prefix="exact3-")).resolve()
os.environ.setdefault("LASER_CACHE_DIR", str(target_dir / "laser-cache"))
tmp = target_dir / "exact3-proofs"
dest = tmp / module
dest.mkdir(parents=True, exist_ok=True)
workspace = tmp / "reference"
laser = os.environ["LASER"]
src = dest / (module + ".lsrk")
os.environ["EXACT_ORACLE"] = str(root / "oracle")
os.environ["TMPDIR"] = str(dest)
os.environ["CARGO_TARGET_DIR"] = str(target_dir)
archiver = shutil.which("llvm-ar")
if archiver:
    ar = dest / "ar"
    if ar.is_symlink():
        ar.unlink()
    ar.symlink_to(archiver)
    os.environ["PATH"] = str(dest) + os.pathsep + os.environ["PATH"]
report = dict(compiler_pin=os.environ["K_PIN"], host=platform.platform(), crate=package)
if sys.argv[1:] != ["k-only"]:
    report.update(rust_pin=os.environ["EXACT3_PIN"],
                  rustc=subprocess.check_output(["rustc", "--version"], text=True).strip())
os.environ.pop("EXACT_WEB_EDIT_TIMING", None)
os.environ.pop("LANE_SKIP_K", None)
bench = sys.argv[1:] == ["bench"]
evidence = dest / ("bench.json" if bench else "evidence.json")
from cross import Target
execution = Target(report)
phase = "setup"


def run(*args, check=True, cwd=root, **kwargs):
    group = report.setdefault(phase, {})
    group.setdefault("commands", []).append(execution.redact(shlex.join(map(str, args)).replace(laser, "$LASER")
        .replace(str(target_dir), "$CARGO_TARGET_DIR").replace(str(root.parents[len(Path(crate).parts)-1]), "$EXACT3")))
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


def audit(text):
    # The compiler checks calls. Check duplicates before flattening the suite.
    code = re.sub(r'b"(?:[^"\\]|\\.)*"','b""',text)
    code = re.sub(r'//.*', '', code)
    names = re.findall(r'^(?:pub )?(?:fn|record|const|sum|owner) +(\w+)',code,re.M)
    assert len(names)==len(set(names)), "duplicate K declaration"
    assert "Slice[i64]" not in code and "Arena[" not in code.replace("Arena[u32]", "")
    assert not re.search(r'\.eq_at\([^,]+,\s*(?!\s*b"")',code), "nonliteral needle"


def zero_probe():
    exe = dest / "zeros"
    run("rustc", *execution.rustc, "--edition=2021", "-O", "oracle/zeros.rs", "-o", exe)
    pairs = run(*execution.runner, exe).stdout.splitlines()
    assert len(pairs) == 4
    probe = dest / "zeros.lsrk"
    checks = []
    for i, line in enumerate(pairs):
        x, y, lo, hi, ordered = line.split()
        for op, expected in [("min", lo), ("max", hi)]:
            args = f"x: f32_from_bits({x}), y: f32_from_bits({y}), ordered: {ordered}"
            checks.append(f"pub fn test_{op}_{i}() -> bool:\n\treturn f32_to_bits(painted_{op}({args}))=={expected}")
    probe.write_text(src.read_text()+"\n"+"\n".join(checks)+"\n")
    checked_tests(probe, 8)
    report[phase]["zero_pairs_x_y_min_max_ordered"] = pairs


def generated():
    zero_probe()
    name = "lane_generated_" + module
    example = workspace / crate / "examples" / (name + ".rs")
    shutil.copyfile("oracle/generated.rs", example)
    cargo("rustc", "--release", "-p", package, "--example", name, "--",
          "-Lnative="+str(dest), "-lstatic="+module)
    example.unlink(missing_ok=True)
    result = run(*execution.runner, target_dir / execution.triple / "release/examples" / name)
    wide = [dict(children=int(n), rust_ns=int(r), k_ns=int(k))
            for n,r,k in re.findall(r"^wide (\d+) (\d+) (\d+)$", result.stderr, re.M)]
    assert [row["children"] for row in wide] == [1000, 4000, 16000]
    report[phase]["wide"] = wide
    print("wide scenes", wide, flush=True)
    counts = {k:int(v) for k,v in (line.split() for line in result.stdout.splitlines())}
    assert counts and min(counts.values()) >= 1_000_000
    report[phase]["generated"] = counts
    print("paired with stock Rust", counts, flush=True)


def checked_tests(path, cases, mutant=False):
    p = run(laser, "test", path, "--native-timeout-ms", "3600000", "--json", check=False)
    v = json.loads(p.stdout)
    assert v["test_report_version"] == 2 and not v["entry_errors"], p.stdout[-1500:]
    entry, = v["entries"]
    assert entry["path"] == str(path) and entry["status"] == "complete", entry.get("error")
    tests = entry["tests"]
    assert len({t["name"] for t in tests}) == len(tests) == cases
    assert all(t["status"] in ("passed", "failed") for t in tests)
    assert v["passed"] + v["failed"] == cases
    assert set(v["arms"]) == {"native-o3", "native-asan-ubsan", "pilot"}
    assert (p.returncode, v["ok"]) == ((1, False) if v["failed"] else (0, True))
    if not mutant:
        assert v["ok"], v["failures"]
        execution.tests(run, path, cases)
    return v


def main():
    global phase
    version = run(laser, "--version").stdout.strip()
    assert "git="+report["compiler_pin"] in version, version
    report["compiler"] = version
    os.environ.pop("LANE_STOCK", None)
    os.environ.pop("LANE_CORRUPT", None)
    # The three overlays borrow one Cargo workspace. Serialize restoration
    # as well as compilation so a dependent never sees an unrelated patch.
    lock = (tmp / "workspace.lock").open("a")
    fcntl.flock(lock, fcntl.LOCK_EX)
    raw = "\n".join(p.read_text() for p in sorted(root.glob("*.lsrk")))
    base = Path(os.environ.get("EXACT3_BASE_K", root.parents[len(Path(crate).parts)-1] / "base"))
    check = run("python3", base/"refresh.py", "vendor/base/007")
    print(check.stdout, end="", flush=True)
    report["base"] = check.stdout.splitlines()[-1].split(": ")[-1]
    deps = "\n".join(re.sub(r"(?m)^from .*\n", "",p.read_text()).replace("pub record ","record ")
                     for p in sorted(root.glob("vendor/**/*.lsrk")))
    src.write_text(deps+"\n"+raw)
    report["sha256"] = digest(src.read_text())
    audit(src.read_text())
    phase = "rung1"
    for target in ["native64","wasm32"]:
        verdict = proof(src,target)
        report[phase][target] = verdict
    run(laser, "build", src, "--lean", "--release", "--emit-abi", dest, "--static-lib",
        dest / f"lib{module}.a")
    os.environ["LANE_ABI"] = str(dest / f"{module}.rs")
    if sys.argv[1:] == ["k-only"]:
        run(laser, "build", src, "--target=wasm32", "--release", "--lean",
            "--wasm-ld-arg", "-zstack-size=1048576", "-o", dest/"standalone.wasm")
        print(module, report["sha256"], "native and Wasm built without Rust")
        return
    execution.library(run, dest)
    table = dest/"unicode"
    run("rustc", *execution.rustc, "--edition=2021", "-O", "oracle/unicode.rs", "-o", table)
    current = run(*execution.runner, table).stdout
    assert re.search(r'NONPRINT: Slice\[u8\]=b"([^"]+)"',raw)[1] == current
    report["debug_table_sha256"] = digest(current)
    tree = Path(os.environ["RUST_TREE"]).resolve(strict=True)
    os.environ["RUST_TREE"] = str(tree)
    if not (tree/"Cargo.lock").is_file():
        raise RuntimeError("RUST_TREE must point at the pinned Exact3 workspace")
    # Recreate the same paths every time so Cargo can reuse its artifacts.
    # The overlay contains only private copies, never links to the reference.
    if workspace.exists():
        if not (workspace/".exact3-proof-copy").is_file():
            raise RuntimeError("refusing to replace an unrelated workspace")
        shutil.rmtree(workspace)
    workspace.mkdir()
    (workspace/".exact3-proof-copy").touch()
    def omit(directory, names):
        return {n for n in names if n in (".git","target") or
                (Path(directory)/n).resolve() == target_dir}
    shutil.copytree(tree,workspace,dirs_exist_ok=True,ignore=omit)
    if bench:
        assert not execution.cc, "run the RSS benchmark on its build host"
        phase = "bench"
        example = workspace / crate / "examples"
        example.mkdir(exist_ok=True)
        shutil.copyfile("oracle/bench.rs",example/"lane_bench.rs")
        cargo("rustc", "--release", "-p", package, "--example", "lane_bench", "--",
              "-Lnative="+str(dest), "-lstatic="+module)
        exe = Path(os.environ["CARGO_TARGET_DIR"])/"release/examples/lane_bench"
        for side in ["rust","k","paired"]:
            p = run("time", ("-l" if sys.platform=="darwin" else "-v"),exe,side,env=dict(os.environ, LC_ALL="C"))
            if sys.platform=="darwin":
                rss = int(re.search(r"(\d+)\s+maximum resident",p.stderr)[1])
            else:
                rss = 1024*int(re.search(r"Maximum resident set size .*?:\s*(\d+)",p.stderr)[1])
            report[phase][side] = dict(max_rss_bytes=rss, samples=p.stdout.splitlines())
            print(side, rss, p.stdout)
        return
    phase = "rung2"
    from capture import harvest,vectors
    data = vectors(harvest(run,cargo,workspace,tree,dest,report[phase] if phase in report else report))
    data += reference("extra")
    cases = data.count("pub fn test_")
    assert cases > 0
    (dest/"vectors.lsrk").write_text(data)
    frozen = Path("oracle/vectors.txt")
    assert frozen.read_text()==data, "Rust vectors changed"
    vectors_count=cases
    data+="\n"+Path("oracle/private.lsrk").read_text()+"\n"+Path("oracle/guards.lsrk").read_text()
    cases=data.count("pub fn test_")
    suite = dest/"suite.lsrk"
    suite.write_text(src.read_text()+"\n"+data)
    audit(suite.read_text())
    v = checked_tests(suite, cases)
    report[phase]["test_report_version"] = v["test_report_version"]
    group = report[phase]
    group.update(vectors=vectors_count, private=cases-vectors_count, vectors_sha256=digest(frozen.read_text()), arms=v["arms"], rejected=[])
    print(module, cases, "passed", flush=True)
    phase = "generated_inputs"
    generated()
    loans = dest / "loans"
    run("rustc", *execution.rustc, "--edition=2021", "-O", "oracle/loans.rs", "-Lnative="+str(dest),
        "-lstatic="+module, "-o", loans)
    report[phase]["field_bytes"] = int(run(*execution.runner, loans).stdout)
    assert report[phase]["field_bytes"] > 2 * 65536
    phase = "integration"
    from adapter.integrate import integrate
    report[phase]={}
    integrate(cargo,workspace,tree,crate,dest,report[phase])
    # Rust and mutation evidence remains available even if the final link fails.
    phase = "mutations"
    import fast
    rows = Path("oracle/mutations.tsv").read_text().splitlines()
    pairs = [row.split("\t") for row in rows]
    assert all(len(pair) == 2 and pair[0] in raw for pair in pairs)
    names = fast.names_in(data)
    assert len(names) == cases
    metadata = fast.manifest(version, suite)
    proof_path = Path("oracle/faults.json")
    previous = json.loads(proof_path.read_text()) if proof_path.exists() else {}
    archive = fast.verify_samples()
    cached = previous.get("manifest") == metadata
    report[phase] = dict(cached=cached, archived_samples=archive,
                         replay_sha256=digest(json.dumps(metadata, sort_keys=True)))
    if cached:
        rejected = previous["refusals"]
    else:
        probe = dest/"fast.lsrk"
        probe.write_text(fast.program(suite.read_text(), names))
        assert fast.first(run, probe, names) == "", "unchanged fast replay failed"

        def mutation(item):
            index, (old,new) = item
            mut = dest/f"mut_{index}.lsrk"
            changed = deps+"\n"+raw.replace(old, new, 1)+"\n"+data
            mut.write_text(fast.program(changed, names))
            failed = fast.first(run, mut, names)
            if failed:
                return ["fast",failed]
            mut.write_text(changed)
            verdict = checked_tests(mut, cases, mutant=True)
            assert verdict["failed"], f"mutation survived: {old} -> {new}"
            failed = next(t["name"] for t in verdict["entries"][0]["tests"] if t["status"]=="failed")
            return ["three-arm",failed]

        with ThreadPoolExecutor(max_workers=2) as workers:
            rejected = list(workers.map(mutation,enumerate(pairs)))
    assert len(rejected)==len(pairs)>0
    assert all(kind in ("fast","three-arm") and name in names for kind,name in rejected)
    proof_data = json.dumps(dict(manifest=metadata, refusals=rejected), indent=2)+"\n"
    (dest/"faults.json").write_text(proof_data)
    report[phase].update(refused=len(rejected), proof_sha256=digest(proof_data))
    group["rejected"] = pairs
    print("Mutations", len(rejected), "verified by hash" if cached else "refused", flush=True)
    phase = "wasm"
    wasm = dest/"suite.wasm"
    run(laser, "build", suite, "--target=wasm32", "--release", "--lean",
        "--wasm-ld-arg", "-zstack-size=1048576", "-o", wasm)
    count = int(run("node", "oracle/wasm.js", wasm).stdout.split()[-1])
    assert count == cases
    report[phase]["passed"] = count
    print("Wasm", count, flush=True)


try:
    main()
    if report.get("integration",{}).get("failed"):
        print(report["integration"]["failure"])
        print("Stock and overlay have identical test failures.")
finally:
    if sys.argv[1:] != ["k-only"]:
        evidence.write_text(json.dumps(report, indent=2)+"\n")
        print("Report", evidence)
