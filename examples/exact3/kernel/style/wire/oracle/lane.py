"""Rebuild just the wire library and exercise the real style and SVG crates."""
from pathlib import Path
import hashlib, json, os, re, runpy, shutil, statistics, subprocess, sys

here = Path(__file__).resolve().parent
os.chdir(here.parents[1])
sys.path.insert(0, str(Path("oracle").resolve()))
mode = sys.argv[1:]
sys.argv = sys.argv[:1]
import check as c
import bypass, writers

wire = runpy.run_path(str(here/"run.py"))
work = c.work
abi = c.abi
report = c.report
bench = mode == ["bench"]
assert mode in ([], ["bench"], ["build"], ["slice"])
las = c.laser
run = c.run


def install(folder):
    dest = work/folder
    if dest.exists():
        shutil.rmtree(dest)
    dest = c.workspace(folder)
    root = dest/"kernel/style"
    # The lead's locked standalone manifest includes this development dependency.
    with (root/"Cargo.toml").open("a") as out:
        out.write('\n[dev-dependencies]\nlibm = "=0.2.16"\n')
    ex = root/"examples"
    ex.mkdir(exist_ok=True)
    if folder == "integrated":
        if mode==["slice"] or bench:
            runpy.run_path(str(here/"overlay.py"))["apply"](dest)
        else:
            for group in writers.entries():
                if group.parent.name in ("environment","calc","shapes","colors","roles","grid","timelines","svg","gradients","effects","properties_text","wire"):
                    runpy.run_path(str(group/"overlay.py"))["apply"](dest)
                    c.stage.setdefault("adapters",[]).append(group.parent.name)
                    if (group/"observe.py").exists(): runpy.run_path(str(group/"observe.py"))["install"](root,True)
                    if (group/"access.rs").exists() and group.parent.name!="wire":
                        with (root/"src/style.rs").open("a") as f: f.write("\n"+(group/"access.rs").read_text())
            writers.join_cell_tree(dest)
        if mode!=["slice"]:
            path=root/"src/position_try.rs"
            tests=path.read_text().split("#[cfg(test)]",1)[1]
            path.write_text(Path("oracle/adapter/position_try.rs").read_text()+"\n#[cfg(test)]"+tests)
    with (root/"src/style.rs").open("a") as f:
        f.write("\n"+(here/"access.rs").read_text())
    shutil.copy(here/"reference.inc",ex/"wire_reference.inc")
    shutil.copy(here/"examples.rs", ex/"wire.rs")
    shutil.copy("oracle/bench.rs", ex/"bench.rs")
    shutil.copy(here/"bench.rs", ex/"wire_bench.rs")
    return ex


def bindings():
    if abi.exists():
        shutil.rmtree(abi)
    abi.mkdir(parents=True)
    src = work/"style.lsrk"
    # Build the actual joined production library for the integration run.
    from groups import declared
    from join import joined, publish
    body=wire["code"]() if mode==["slice"] else joined(c,report.setdefault("groups",{}))
    declared(body)
    if mode!=["slice"]: publish(body, work/"api.lsrk")
    src.write_text(body)
    c.stage = report["rung1"]
    c.stage["sha256"] = hashlib.sha256(src.read_bytes()).hexdigest()
    c.stage["compiler_sha256"] = hashlib.sha256(Path(las).read_bytes()).hexdigest()
    c.verify(src, "native64")
    run(las,"build",src,"--release","--lean","--emit-abi",abi,"--static-lib",abi/"libstyle.a","--json")
    if mode != ["build"] and not bench:
        path=abi/"style.rs"
        bypass.instrument(path)
        # One more control after the real K call and all its edits.
        # An adapter substituting the stock answer ignores this challenge.
        def replace_answer(m):
            name = m[1]
            return m[0].replace("    Ok(out_ret)", """
    static REPLACE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *REPLACE.get_or_init(|| std::env::var("KS_REPLACE_K").as_deref()==Ok("%s")) {
        return Ok(Default::default());
    }
    Ok(out_ret)""" % name)
        text=re.sub(r"(?ms)^pub fn (ks_\w+)\(.*?^}",replace_answer,path.read_text())
        path.write_text(text)
    run("rustc","-O","--edition=2021","--crate-name","laser_style","--crate-type","rlib",
        abi/"style.rs","-Lnative="+str(abi),"-lstatic=style","--out-dir",abi)
    flags = f"-Ldependency={abi} --extern=laser_style={abi}/liblaser_style.rlib"
    return dict(RUSTFLAGS=flags,RUSTDOCFLAGS=flags)


def wasm(path):
    dest = path.with_suffix(".wasm")
    run(las,"build",path,"--release","--target=wasm32","--lean","-o",dest,"--json")
    c.stage[dest.name] = dest.stat().st_size
    return dest


def replay():
    c.stage = report["rung2"]
    src = work/"replay.lsrk"
    src.write_text(wire["code"]()+wire["tests"]())
    result = json.loads(run(las,"test",src,"--json"))
    assert result["ok"] and result["arms"] == c.arms and result["passed"]>0
    assert [entry["status"] for entry in result["entries"]]==["complete"]
    c.stage.update(passed=result["passed"],arms=c.arms)
    c.stage = report["wasm32"]
    c.verify(work/"style.lsrk","wasm32")
    wasm(work/"style.lsrk")
    c.stage["tests"] = json.loads(run("node","oracle/wasm.mjs",wasm(src)))
    assert len(c.stage["tests"]) == result["passed"]
    print("replay", result["passed"],flush=True)


def vectors(folder, env):
    data = c.cargo(folder,"run","-p","exact-kernel-style","--example","wire",env=env)
    want = (here/"vectors.txt").read_text()
    if data != want:
        for i,(a,b) in enumerate(zip(data.splitlines(),want.splitlines())):
            if a!=b:
                raise AssertionError((i,a,b))
        raise AssertionError((len(data),len(want)))
    c.stage[folder+"_vectors"] = dict(count=len(data.splitlines()),sha256=hashlib.sha256(data.encode()).hexdigest())


def suites(folder, env):
    out={}
    for package in ["exact-kernel-style","exact-svg-file"]:
        trace = work/("trace_"+package)
        trace.write_text("")
        log=c.cargo(folder,"test","-p",package,env=dict(env,KS_TRACE_PATH=str(trace)))
        rows=re.findall(r"test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored; .*? (\d+) filtered out",log)
        assert rows and all(f==i==s=="0" for _,f,i,s in rows),log
        out[package]=sum(int(n) for n,*_ in rows)
        if folder=="integrated":
            calls = sorted(set(trace.read_text().splitlines()))
            assert calls,package
            c.stage.setdefault("bindings",{})[package]=calls
        print(folder,package,out[package],flush=True)
    c.stage[folder]=out


def skips():
    exe = c.target/"integrated/release/examples/wire"
    trace = work/"trace"
    trace.write_text("")
    positive = run(exe,env=dict(KS_TRACE_PATH=str(trace)))
    seen = {x for x in trace.read_text().splitlines() if x.startswith(("ks_wire","ks_row_json","ks_reader","ks_writer"))}
    required = {"ks_wire_comparison"} | set(re.findall(r"(?:k|laser_style)::(ks_\w+)\(", "".join(
        (here/name).read_text() for name in ("adapter/motion.inc","codec.inc","overlay.py","json.inc","dim.inc"))))
    assert positive == (here/"vectors.txt").read_text()
    for switch,label in (("KS_SKIP_K","skipped"),("KS_REPLACE_K","replaced")):
        outcomes = {}
        for name in sorted(seen):
            trace.write_text("")
            opts = dict(os.environ, KS_TRACE_PATH=str(trace))
            opts[switch]=name
            r = subprocess.run([exe], env=opts, capture_output=True, timeout=35)
            assert name in trace.read_text().splitlines(), name
            outcomes[name] = dict(exit=r.returncode, output_changed=r.stdout != positive.encode())
        refused = sorted(name for name, result in outcomes.items()
                         if result["exit"] or result["output_changed"])
        c.stage[label+"_results"] = outcomes
        c.stage[label+"_calls"] = refused
        assert seen.union(required) == set(refused), (label, sorted(seen.union(required)-set(refused)))
        print(label,"bindings refused",len(refused),flush=True)


def timing(env,example,workload):
    for folder in ("stock","integrated"):
        c.cargo(folder,"build","-p","exact-kernel-style","--example",example,env=env if folder=="integrated" else None)
    pairs=[]
    expected=None
    for i in range(9):
        sample={}
        order=["stock","integrated","control"]
        order=order[i%3:]+order[:i%3]
        if i%2: order.reverse()
        for key in order:
            folder="stock" if key=="control" else key
            exe=c.target/folder/"release/examples"/example
            output=work/"timed"
            with output.open("wb") as stream:
                pid=os.fork()
                if pid==0:
                    os.dup2(stream.fileno(),1)
                    os.execv(exe,[str(exe)])
                _,status,usage=os.wait4(pid,0)
                assert status==0
            *answers,total=output.read_text().splitlines()
            ns,check=map(int,total.split())
            if expected is None: expected=answers,check
            assert expected==(answers,check) and len(answers)==7
            sample[key]=dict(ns=ns,peak_rss_bytes=usage.ru_maxrss*(1 if sys.platform=="darwin" else 1024))
        pairs.append(sample)
        print(sample,flush=True)
    report.setdefault("benchmarks",{})[example]=dict(workload=workload,calls=140000,
                  warmup=7000,samples=pairs,outputs=expected,
                  paired_change_pct=statistics.median(100*(p["integrated"]["ns"]/p["stock"]["ns"]-1) for p in pairs))


def main():
    report["compiler_pin"]=run("git","rev-parse","--verify",os.environ["K_PIN"]+"^{commit}").strip()
    report["rustc"]=run("rustc","--version").strip()
    assert report["rust_pin"] and report["rustc"].split()[1]==os.environ["RUSTUP_TOOLCHAIN"]
    from snapshot import validate
    report["setup"]["base"] = validate()
    env=bindings()
    if mode==["build"]:
        wasm(work/"style.lsrk")
        return
    stock=install("stock")
    install("integrated")
    if bench:
        timing(env,"bench","position-try parse, canonical CSS and drop")
        timing(env,"wire_bench","dimension patch, UTF-8, backpatch, alignment, read, JSON and drop")
        return
    c.stage=report["setup"]
    vectors("stock",{})
    replay()
    if mode==["slice"]: return
    c.stage=report["rung3"]
    vectors("integrated",env)
    suites("stock",{})
    suites("integrated",env)
    assert c.stage["stock"]==c.stage["integrated"]
    skips()
    c.stage=report["rung2"]
    runpy.run_path(str(here/"generated.py"))["generated"](c.cargo,stock,c.stage,env)
    from audit import fault_tests
    c.stage["mutations"]=fault_tests(wire,c,writers)
    print(len(c.stage["mutations"]["refused"]), "seeded changes refused")


if __name__=="__main__":
    try:
        main()
    except Exception as error:
        report["failures"].append(str(error))
        raise
    finally:
        if mode!=["build"]:
            dest=here.parent/("baseline.json" if bench else "evidence.json")
            dest.write_text(json.dumps(report,indent=2)+"\n")
