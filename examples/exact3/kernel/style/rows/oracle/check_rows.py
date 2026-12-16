"""Use the lead's production join, Cargo workspace and adapters for rows."""
import hashlib, json, os, re, runpy, shutil, subprocess, sys
from pathlib import Path
from statistics import median

sys.path.insert(0, str(Path("oracle").resolve()))
import check as c
import writers, bypass, snapshot, link
from run import code, tests

here = Path("rows/oracle")
report = c.report
work = c.work
abi = c.abi

def workspace(name):
    dest = work/name
    if dest.exists():
        shutil.rmtree(dest)
    dest = c.workspace(name)
    c.prepare_generator(dest)
    if name == "integrated":
        c.overlay(dest, not c.bench)
    writers.install(dest, name == "integrated")
    return dest/"kernel/style/examples"

def example(folder, env=None):
    return c.cargo(folder, "run", "-p", "exact-kernel-style", "--example", "rows", env=env)

def benchmark(env, report=report):
    bins = {}
    for folder in ("stock", "integrated"):
        ex = workspace(folder)
        shutil.copy("oracle/bench.rs", ex)
        c.cargo(folder, "build", "-p", "exact-kernel-style", "--example", "bench",
                env=env if folder=="integrated" else None)
        bins[folder] = c.target/folder/"release/examples/bench"
    samples = []
    timer = shutil.which("time")
    gnu = subprocess.run([timer, "--version"], capture_output=True).returncode == 0
    expected = None
    for i in range(9):
        order = ["stock", "integrated", "control"]
        order = order[i%3:] + order[:i%3]
        if i%2:
            order.reverse()
        sample = {}
        for arm in order:
            flags = ["-f", "%M maximum resident set size"] if gnu else ["-l"]
            cmd = [timer, *flags, str(bins.get(arm, bins["stock"]))]
            p = subprocess.run(cmd, text=True, capture_output=True, check=True)
            *answers, totals = p.stdout.splitlines()
            ns, checksum = map(int, totals.split())
            if expected is None:
                expected = answers, checksum
            assert expected == (answers, checksum) and len(answers)==7
            rss = int(re.search(r"(\d+)\s+maximum resident set size",p.stderr)[1])
            sample[arm] = dict(ns=ns, peak_rss_bytes=rss*(1024 if gnu else 1))
        samples.append(sample)
        print(sample, flush=True)
    report.update(workload="position-try parse, canonical CSS and drop", calls=140000,
                  warmup=7000, samples=samples, outputs=expected,
                  paired_change_pct=median(100*(r["integrated"]["ns"]/r["stock"]["ns"]-1) for r in samples))

def audit(mode):
    # Omit each rows binding independently. A mismatched vector, failed
    # assertion or a different generated constant must expose every skip.
    paths = [here/"overlay.py", here/"values.py", here/"color.py", *here.glob("*.inc")]
    names=set(re.findall(r"(?:k|laser_style)::(ks_rows_\w+)\(", "\n".join(p.read_text() for p in paths)))
    host=work/"build_rows"
    dest=work/"integrated/kernel/style"
    c.run("rustc","--edition=2021",dest/"k_build.rs","-Ldependency="+str(abi),"--extern",
          "laser_style="+str(abi/"liblaser_style.rlib"),"-o",host)
    trace=work/"bindings"
    def invoke(program, key):
        trace.write_text("")
        path=work/"forwarded.rs"
        path.unlink(missing_ok=True)
        p=subprocess.run([program],cwd=dest,capture_output=True,timeout=60,
            env=dict(os.environ,OUT_DIR=str(work),KS_TRACE_PATH=str(trace),**{mode:key}))
        raw=p.stdout+(path.read_bytes() if path.exists() else b'')
        return set(trace.read_text().splitlines()),p.returncode,hashlib.sha256(raw).hexdigest()
    refused={}
    for binary in (host,c.target/"integrated/release/examples/rows"):
        calls,rc,digest=invoke(binary,"")
        assert rc==0
        for key in sorted(names & calls):
            seen,rc,other=invoke(binary,key)
            assert key in seen
            if rc or other!=digest:
                refused[key]=dict(program=binary.name,exit=rc,changed=other!=digest)
    assert names and names==refused.keys(),sorted(names-refused.keys())
    return refused

def verify_rows(body,env):
    c.stage=report["setup"]
    ex=workspace("stock")
    raw=example("stock")
    assert raw==(here/"vectors.txt").read_text()
    c.stage["vectors"]=len(raw.splitlines())
    c.stage["sha256"]=hashlib.sha256(raw.encode()).hexdigest()
    print("Rust vectors",c.stage["vectors"],flush=True)
    runpy.run_path(str(here/"generated.py"))["generated"](c.cargo,ex,c.stage,env)
    c.stage=report["rung2"]
    replay=work/"rows_replay.lsrk"
    replay.write_text(link.fixtures(c,body))
    result=json.loads(c.run(c.laser,"test",replay,"--json"))
    assert result["ok"] and result["arms"]==c.arms and result["passed"]>0
    c.stage.update(arms=c.arms,passed=result["passed"])
    print("three arms",result["passed"],flush=True)
    c.stage=report["wasm32"]
    wasm=work/"rows.wasm"
    c.run(c.laser,"build",replay,"--release","--lean","--target=wasm32","-o",wasm,"--json")
    c.stage["tests"]=json.loads(c.run("node","oracle/wasm.mjs",wasm))
    assert len(c.stage["tests"])==result["passed"]
    c.stage=report["rung3"]
    workspace("integrated")
    got=example("integrated",env)
    for i,(before,after) in enumerate(zip(raw.splitlines(),got.splitlines())):
        assert before==after,(i,before,after)
    assert got==raw
    c.stage["vectors"]=len(got.splitlines())
    for name in ("stock","integrated"):
        # No original examples exist in this package. Remove generated
        # oracle binaries from the set of additional Cargo test targets.
        if not (c.rust/"kernel/style/examples").exists():
            shutil.rmtree(work/name/"kernel/style/examples")
        c.stage[name]=c.suites(c.cargo,name,env if name=="integrated" else None,{}, {})
        print(name,c.stage[name],flush=True)
        if name=="integrated":
            for pkg in c.stage[name]:
                actual=(c.target/("trace_"+pkg)).read_text().splitlines()
                c.stage[pkg]=sorted({x for x in actual if x.startswith("ks_rows_")})
                assert c.stage[pkg],pkg
    assert c.stage["stock"]==c.stage["integrated"]
    c.stage["bypass"]=audit("KS_SKIP_K")
    c.stage["replaced"]=audit("KS_REPLACE_K")
    print("binding skips refused",len(c.stage["bypass"]),flush=True)
    import faults,sweep
    c.stage=report["rung2"]
    c.stage["faults"]=[faults.check(core) for core in (True,False)]
    files=(here.parent/"SOURCES.txt").read_text().splitlines()
    import dispatch
    import shared_cases
    link.previous(files[:8])
    c.stage["providers"]={}
    for file in files[9:]:
        key=Path(file).stem
        shared_cases.sweep(c,body,key)
        source,case,_=shared_cases.cases(c,body,key)
        c.stage["providers"][key]=writers.mutation_pass(here/key,source,case,c.run,c.laser,c.arms,work)
    dispatch.sweep()
    parts,fixture=dispatch.inputs()
    body=(here.parent/"dispatch.lsrk").read_text().join(parts)
    c.stage["routing"]=writers.mutation_pass(here/"dispatch",body,fixture,c.run,c.laser,c.arms,work)
    import results
    c.stage["sweeps"]=results.totals(files)
    print("targeted faults",sum(len(d["refused"]) for d in c.stage["faults"])+len(c.stage["routing"]["refused"])+sum(len(p["refused"]) for p in c.stage["providers"].values()))

def main():
    work.mkdir(parents=True,exist_ok=True)
    c.stage["base"] = snapshot.validate()
    report["compiler_pin"] = c.run("git","rev-parse","--verify",os.environ["K_PIN"]+"^{commit}").strip()
    if not c.standalone:
        report["rustc"] = c.run("rustc","--version").strip()
        assert report["rustc"].split()[1] == os.environ["RUSTUP_TOOLCHAIN"]
        assert report["rust_pin"] and c.rust
    assert Path("shared/types.lsrk").read_bytes()==Path("types.lsrk").read_bytes()
    body = link.production(c,c.stage)
    c.declared(body)
    src = work/"style.lsrk"
    src.write_text(body)
    c.stage = report["rung1"]
    c.stage["sha256"] = hashlib.sha256(body.encode()).hexdigest()
    c.stage["compiler_sha256"] = hashlib.sha256(Path(c.laser).read_bytes()).hexdigest()
    abi.mkdir(exist_ok=True)
    for arch in ("native64","wasm32"):
        c.verify(src,arch)
    print("verified", c.stage["native64"], flush=True)
    c.run(c.laser,"build",src,"--release","--lean","--emit-abi",abi,"--static-lib",abi/"libstyle.a","--json")
    if not c.bench:
        c.run(c.laser,"build",src,"--release","--lean","--target=wasm32","-o",work/"style.wasm","--json")
        c.stage["wasm_bytes"]=(work/"style.wasm").stat().st_size
    if c.standalone:
        return
    if not c.bench:
        link.instrument(abi/"style.rs",bypass)
    c.run("rustc","-O","--edition=2021","--crate-name","laser_style","--crate-type","rlib",
          abi/"style.rs","-Lnative="+str(abi),"-lstatic=style","--out-dir",abi)
    flags = f"-Ldependency={abi} --extern=laser_style={abi}/liblaser_style.rlib"
    env = dict(RUSTFLAGS=flags, RUSTDOCFLAGS=flags)
    if c.bench:
        benchmark(env)
        return
    verify_rows(body,env)

if __name__ == "__main__":
    try:
        main()
    except Exception as e:
        report["failures"].append(repr(e))
        raise
    finally:
        if not c.standalone:
            path = Path("rows")/("baseline.json" if c.bench else "evidence.json")
            path.write_text(json.dumps(report,indent=2)+"\n")
