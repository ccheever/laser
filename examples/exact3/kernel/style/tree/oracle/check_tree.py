"""Tree checks use the published join and the lead's disposable Cargo workspaces."""
from pathlib import Path
import hashlib, json, os, re, shutil, sys

sys.path.insert(0, str(Path("oracle").resolve()))
import check as c
import snapshot, run, sessions, generated, bench

here = Path("tree/oracle")
report = c.report
report["group"] = "tree"
work, abi = c.work, c.abi

def joined_modules():
    import csv, tempfile
    # The storage writer publishes these paths in the aggregate ledger.
    # Run the original validator on that subset in a disposable directory.
    ledger = Path("storage/coverage.csv")
    if len(ledger.read_text().splitlines()) != 1:
        return c.prepare(work, {}, False)
    root = Path.cwd()
    with open("GROUPS.tsv") as src:
        groups = {r["group"]:r["paths"].split(",") for r in csv.DictReader(src,delimiter="\t")}
    with tempfile.TemporaryDirectory(dir=work) as directory:
        dest = Path(directory)
        for name in ["GROUPS.tsv", *groups]:
            if name != "storage":
                (dest/name).symlink_to(root/name)
        shutil.copytree("storage",dest/"storage")
        with open("coverage.csv") as inp, (dest/ledger).open("w") as out:
            rows = csv.DictReader(inp)
            writer = csv.DictWriter(out,fieldnames=rows.fieldnames)
            writer.writeheader()
            writer.writerows(r for r in rows if r["rust_path"] in groups["storage"])
        try:
            os.chdir(dest)
            return c.prepare(work, {}, False)
        finally:
            os.chdir(root)

def library():
    c.stage = report["rung1"]
    shutil.rmtree(abi, ignore_errors=True)
    abi.mkdir(parents=True)
    body = c.production(joined_modules())
    c.declared(body)
    src = work/"style.lsrk"
    src.write_text(body)
    c.stage.update(sha256=hashlib.sha256(body.encode()).hexdigest(),
                   compiler_sha256=hashlib.sha256(Path(c.laser).read_bytes()).hexdigest())
    c.verify(src, "native64")
    print("native", c.stage["native64"], flush=True)
    c.run(c.laser, "build", src, "--release", "--lean", "--emit-abi", abi,
          "--static-lib", abi/"libstyle.a", "--json")
    if not c.bench:
        c.stage = report["wasm32"]
        c.verify(src, "wasm32")
        print("wasm", c.stage["wasm32"], flush=True)
        c.run(c.laser, "build", src, "--release", "--lean", "--target=wasm32",
              "-o", work/"style.wasm", "--json")
    if c.standalone:
        return
    if not c.bench:
        c.bypass.instrument(abi/"style.rs")
    c.run("rustc", "-O", "--edition=2021", "--crate-name", "laser_style", "--crate-type", "rlib",
          abi/"style.rs", "-Lnative="+str(abi), "-lstatic=style", "--out-dir", abi)
    flags = f"-Ldependency={abi} --extern=laser_style={abi}/liblaser_style.rlib"
    return dict(RUSTFLAGS=flags, RUSTDOCFLAGS=flags)

def workspace(key):
    shutil.rmtree(work/key, ignore_errors=True)
    dest = c.workspace(key)
    c.prepare_generator(dest)
    integrated = key == "integrated"
    if integrated:
        c.overlay(dest, not c.bench)
    c.writers.install(dest, integrated)
    if integrated:
        path = "kernel/style/src/style_tree.rs"
        tests = (c.rust/path).read_text().split("#[cfg(test)]\nmod tests {", 1)[1]
        assert tests in (dest/path).read_text()
    return dest/"kernel/style/examples"

def example(key, env):
    data = c.cargo(key, "run", "-p", "exact-kernel-style", "--example", "tree", env=env)
    want = (here/"vectors.txt").read_text()
    if data != want:
        for i, (a,b) in enumerate(zip(data.splitlines(), want.splitlines())):
            assert a==b, (key,i,a,b)
        raise AssertionError((key,len(data),len(want)))
    c.stage["vectors"] = dict(count=len(data.splitlines()), sha256=hashlib.sha256(data.encode()).hexdigest())
    print(key, c.stage["vectors"], flush=True)

def bypass():
    import subprocess
    exe = c.target/"integrated/release/examples/tree"
    trace = work/"tree.calls"
    source = (work/"integrated/kernel/style/src/style_tree.rs").read_text()
    required = set(re.findall(r"k::(ks_\w+)\(",source))
    # Include the imported providers called through typed style methods.
    required.update({"ks_style_props_set_resolved", "ks_style_props_apply_patch",
                     "ks_style_props_copy_rows", "ks_pt_label"})
    def invoke(key):
        trace.write_text("")
        p = subprocess.run([exe], env=dict(os.environ,KS_TRACE_PATH=str(trace),KS_SKIP_K=key),
                           cwd=work/"integrated",capture_output=True,timeout=60)
        return p, set(trace.read_text().splitlines())
    control, seen = invoke("")
    assert control.returncode==0 and control.stdout==(here/"vectors.txt").read_bytes()
    assert required and required<=seen, required-seen
    refused = {}
    for key in sorted(required):
        result, calls = invoke(key)
        assert key in calls
        if result.returncode or result.stdout!=control.stdout:
            refused[key]=dict(exit=result.returncode,output_changed=result.stdout!=control.stdout)
    assert refused.keys()==required, required-refused.keys()
    return refused

def tree_tests(env):
    build = c.cargo("integrated","test","--no-run","-p","exact-kernel-style",
                    "--lib","--message-format=json",env=env)
    events = [json.loads(line) for line in build.splitlines() if line.startswith("{")]
    exe, = [e["executable"] for e in events if e.get("executable")
            and e["target"]["name"]=="exact_kernel_style" and e["profile"]["test"]]
    names = [line.removesuffix(": test") for line in c.run(exe,"--list").splitlines()
             if line.startswith("style_tree::tests::") and line.endswith(": test")]
    assert len(names)==3, names
    trace = work/"one-test.calls"
    results = {}
    for name in names:
        key = "ks_tree_cache" if "::uikit_" in name else "ks_tree_project"
        for skip in ("", key):
            trace.write_text("")
            out = c.run(exe,"--exact",name,rejected=bool(skip),
                        env=dict(KS_TRACE_PATH=str(trace),KS_SKIP_K=skip))
            assert key in trace.read_text().splitlines(), (name,key)
            assert ("1 failed" if skip else "1 passed") in out, out
        results[name] = key
    return results

def validate(ex, env):
    import faults, regressions
    c.stage = stage = report["rung2"]
    stage["vectors"] = report["setup"]["vectors"]
    path = work/"tree_tests.lsrk"
    path.write_text(run.code()+"\n"+run.tests())
    result=json.loads(c.run(c.laser,"test",path,"--json"))
    assert result["ok"] and result["arms"]==c.arms and result["passed"]>0
    stage.update(passed=result["passed"],arms=c.arms)
    wasm = work/"tree_tests.wasm"
    proof=json.loads(c.run(c.laser,"build",path,"--release","--lean","--target=wasm32","-o",wasm,"--json"))
    names=json.loads(c.run("node","oracle/wasm.mjs",wasm))
    assert len(names)==result["passed"]
    report["wasm32"].update(tests=names, replay=dict(approved=proof["lean_approved"],
        residual=proof["lean_total"]-proof["lean_approved"]))
    print("tree replay",len(names),flush=True)
    generated.generated(c.cargo,ex,stage,env)
    c.stage = integrated = report["rung3"]
    integrated["skipped_calls"] = bypass()
    print("binding omissions",len(integrated["skipped_calls"]),flush=True)
    integrated["tree_sessions"] = sessions.compare(c.cargo,work,env)
    print("tree sessions",integrated["tree_sessions"],flush=True)
    integrated["stock"]=c.suites(c.cargo,"stock",None,{})
    integrated["overlay"]=c.suites(c.cargo,"integrated",env,
        integrated.setdefault("parse_calls",{}),integrated.setdefault("row_calls",{}))
    assert integrated["stock"]==integrated["overlay"]
    calls = (c.target/"trace_exact-kernel-style").read_text().splitlines()
    integrated["tree_bindings"]=sorted({key for key in calls if key.startswith("ks_tree_")})
    assert {"ks_tree_apply","ks_tree_project","ks_tree_resolve"}<=set(calls)
    integrated["tree_tests"] = tree_tests(env)
    print("tree unit test omissions",integrated["tree_tests"],flush=True)
    integrated["dependent"]=regressions.dependent(c.cargo,c.run,work,env)
    print("suites",integrated["overlay"],flush=True)
    c.stage = stage
    stage["mutations"]=faults.validate(c)
    stage["refused"]=[name for item in stage["mutations"].values() for name in item["refused"]]
    print("targeted faults",len(stage["refused"]),flush=True)
    import sweeps
    stage["sweeps"]=sweeps.verify()

def check():
    c.stage["base"] = snapshot.validate()
    report["compiler_pin"] = c.run("git","rev-parse","--verify",os.environ["K_PIN"]+"^{commit}").strip()
    if c.standalone:
        return library()
    report["rustc"] = c.run("rustc","--version").strip()
    assert report["rustc"].split()[1] == os.environ["RUSTUP_TOOLCHAIN"] and report["rust_pin"]
    work.mkdir(parents=True, exist_ok=True)
    ex = workspace("stock")
    example("stock", None)
    env = library()
    c.stage = report["rung3"]
    workspace("integrated")
    example("integrated", env)
    if c.bench:
        return bench.benchmark(work, c.cargo, env, report)
    validate(ex, env)

if __name__ == "__main__":
    try:
        check()
    except Exception as e:
        report["failures"].append(repr(e))
        raise
    finally:
        if not c.standalone:
            out = here.parent/("baseline.json" if c.bench else "evidence.json")
            out.write_text(json.dumps(report,indent=2)+"\n")
