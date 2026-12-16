"""Rebuild just the calculation library and exercise the real style and SVG crates."""
from pathlib import Path
import csv, hashlib, json, os, re, runpy, shutil, statistics, subprocess, sys

here = Path(__file__).resolve().parent
os.chdir(here.parents[1])
sys.path.insert(0, str(Path("oracle").resolve()))
mode = sys.argv[1:]
sys.argv = sys.argv[:1]
import check as c
import bypass, writers

calc = runpy.run_path(str(here/"run.py"))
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
        runpy.run_path(str(here/"overlay.py"))["apply"](dest)
    runpy.run_path(str(here/"observe.py"))["install"](root, folder=="integrated")
    shutil.copy(here/"examples.rs", ex/"calc.rs")
    shutil.copy(here/"bench.rs", ex/"bench.rs")
    shutil.copy(here/"limits.rs", ex/"limits.rs")
    return ex


def bindings():
    if abi.exists():
        shutil.rmtree(abi)
    abi.mkdir(parents=True)
    src = work/"style.lsrk"
    src.write_text(calc["code"]())
    c.stage = report["rung1"]
    c.stage["sha256"] = hashlib.sha256(src.read_bytes()).hexdigest()
    c.stage["compiler_sha256"] = hashlib.sha256(Path(las).read_bytes()).hexdigest()
    c.verify(src, "native64")
    run(las,"build",src,"--release","--lean","--emit-abi",abi,"--static-lib",abi/"libstyle.a","--json")
    c.stage["native_archive_sha256"] = hashlib.sha256((abi/"libstyle.a").read_bytes()).hexdigest()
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
    if any(ch.isspace() for ch in str(abi)):
        return dict(CARGO_ENCODED_RUSTFLAGS=f"-Ldependency={abi}\x1f--extern=laser_style={abi}/liblaser_style.rlib")
    flags = f"-Ldependency={abi} --extern=laser_style={abi}/liblaser_style.rlib"
    return dict(RUSTFLAGS=flags,RUSTDOCFLAGS=flags)


def wasm(path):
    dest = path.with_suffix(".wasm")
    run(las,"build",path,"--release","--target=wasm32","--lean","-o",dest,"--json")
    c.stage[dest.name] = dest.stat().st_size
    c.stage[dest.name+"_sha256"] = hashlib.sha256(dest.read_bytes()).hexdigest()
    return dest


def replay():
    c.stage = report["rung2"]
    src = work/"replay.lsrk"
    src.write_text(calc["code"]()+calc["tests"]())
    result = json.loads(run(las,"test",src,"--json"))
    assert result["ok"] and result["arms"] == c.arms and result["passed"]>0
    assert [entry["status"] for entry in result["entries"]]==["complete"]
    c.stage.update(passed=result["passed"],arms=c.arms)
    c.stage = report["wasm32"]
    c.verify(work/"style.lsrk","wasm32")
    wasm(work/"style.lsrk")
    c.stage["tests"] = json.loads(run("node","oracle/wasm.mjs",wasm(src)))
    assert len(c.stage["tests"]) == result["passed"]
    actions = work/"actions.lsrk"
    actions.write_text(calc["code"]() + (here/"actions/replay.lsrk").read_text()
                       + (here/"value/replay.lsrk").read_text() + (here/"linked/replay.lsrk").read_text())
    c.stage = report["rung2"]
    added = json.loads(run(las,"test",actions,"--json"))
    assert added["ok"] and added["arms"] == c.arms and added["passed"]>0
    c.stage["actions"] = added["passed"]
    c.stage = report["wasm32"]
    c.stage["actions"] = json.loads(run("node","oracle/wasm.mjs",wasm(actions)))
    assert len(c.stage["actions"]) == added["passed"]
    print("replay", result["passed"], "+", added["passed"], flush=True)


def vectors(folder, env):
    data = c.cargo(folder,"run","-p","exact-kernel-style","--example","calc",env=env)
    want = (here/"vectors.txt").read_text()
    if data != want:
        for i,(a,b) in enumerate(zip(data.splitlines(),want.splitlines())):
            if a!=b:
                raise AssertionError((i,a,b))
        raise AssertionError((len(data),len(want)))
    c.stage[folder+"_vectors"] = dict(count=len(data.splitlines()),sha256=hashlib.sha256(data.encode()).hexdigest())


def limits(env):
    # Rust's release library aborts on panic. Compile the same module
    # separately with unwinding to observe the counter after a refusal.
    def probe(folder, opts):
        src = work / (folder + "_handles.rs")
        module = work / folder / "kernel/style/src/style/intern.rs"
        src.write_text(module.read_text() + "\n" + (here/"handles.rs").read_text())
        flags = ["--extern", "laser_style=" + str(abi/"liblaser_style.rlib"),
                 "-Lnative=" + str(abi)] if opts else []
        run("rustc", "-O", "-Cpanic=unwind", "--edition=2021", src,
            *flags, "-o", src.with_suffix(""))
        handles = run(src.with_suffix(""))
        edges = c.cargo(folder, "run", "-p", "exact-kernel-style",
                        "--example", "limits", env=opts)
        return dict(handles=handles.splitlines(), refusals=edges.splitlines())
    stock = probe("stock", {})
    actual = probe("integrated", env)
    for name in stock:
        assert stock[name] and stock[name] == actual[name], (name, stock[name], actual[name])
        print(name, len(stock[name]), flush=True)
    c.stage["limits"] = stock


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
    exe = c.target/"integrated/release/examples/calc"
    trace = work/"trace"
    trace.write_text("")
    positive = run(exe,env=dict(KS_TRACE_PATH=str(trace)))
    seen = set(trace.read_text().splitlines())
    required = set(re.findall(r"(?:k|laser_style)::(ks_\w+)\(", "".join(
        (here/name).read_text() for name in ("bridge.rs","overlay.py","owner.rs","parse.inc","intern.inc","substitute.inc","wire.inc"))))
    assert positive == (here/"vectors.txt").read_text()
    assert seen == required, (sorted(seen-required), sorted(required-seen))
    c.stage["example_bindings"] = sorted(seen)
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


def timing(env):
    for folder in ("stock","integrated"):
        c.cargo(folder,"build","-p","exact-kernel-style","--example","bench",env=env if folder=="integrated" else None)
    pairs=[]
    expected=None
    for i in range(9):
        sample={}
        order=["stock","integrated","control"]
        order=order[i%3:]+order[:i%3]
        if i%2: order.reverse()
        for key in order:
            folder="stock" if key=="control" else key
            exe=c.target/folder/"release/examples/bench"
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
    report.update(workload="calculation CSS parse, canonical print and drop",calls=140000,
                  warmup=7000,samples=pairs,outputs=expected,
                  paired_change_pct=statistics.median(100*(p["integrated"]["ns"]/p["stock"]["ns"]-1) for p in pairs))


def ledger():
    """Check assignments against the pinned source and the other ledgers."""
    with open("GROUPS.tsv") as src:
        assigned = next(row["paths"] for row in csv.DictReader(src, delimiter="\t")
                        if row["group"] == "calc").split(",")
    rows = {}
    # The root coverage.csv now aggregates all group ledgers.
    for table in Path(".").glob("*/coverage.csv"):
        if not table.is_file():
            continue
        with table.open() as src:
            for row in csv.DictReader(src):
                path = row["rust_path"]
                if path not in assigned:
                    assert table.parent != Path("calc"), path
                    continue
                assert table.parent == Path("calc") and path not in rows, (path, table)
                lines = (c.rust/path).read_bytes().count(b"\n")
                assert lines == int(row["rust_lines"]), (path, lines)
                assert all(Path(k).is_file() for k in row["k_paths"].split()), path
                rows[path] = dict(lines=lines, status=row["status"], rung=int(row["rung"]))
    assert set(assigned) == rows.keys()
    return rows


def main():
    # An archive has no .git. The compiler distribution supplies the pin.
    pin = os.environ["K_PIN"]
    assert re.fullmatch(r"[a-f0-9]{40}", pin)
    assert os.environ.get("LASER_PIN", pin) == pin
    report["compiler_pin"] = pin
    report["compiler_pin_source"] = "K_PIN"
    report["compiler_sha256"] = hashlib.sha256(Path(las).read_bytes()).hexdigest()
    report["rustc"]=run("rustc","--version").strip()
    assert report["rust_pin"] and report["rustc"].split()[1]==os.environ["RUSTUP_TOOLCHAIN"]
    from snapshot import validate
    report["setup"]["base"] = validate()
    env=bindings()
    if mode==["build"]:
        wasm(work/"style.lsrk")
        return
    report["setup"]["coverage"] = ledger()
    stock=install("stock")
    install("integrated")
    if bench:
        timing(env)
        return
    c.stage=report["setup"]
    vectors("stock",{})
    replay()
    if mode==["slice"]: return
    c.stage=report["rung3"]
    vectors("integrated",env)
    limits(env)
    suites("stock",{})
    suites("integrated",env)
    assert c.stage["stock"]==c.stage["integrated"]
    skips()
    runpy.run_path(str(here/"stock_wire.py"))["audit"](c,env,(here/"vectors.txt").read_text())
    c.stage=report["rung2"]
    runpy.run_path(str(here/"generated.py"))["generated"](c.cargo,stock,c.stage,env)
    runpy.run_path(str(here/"generated.py"))["numbers"](c.cargo,stock,c.stage,env)
    receipts=runpy.run_path(str(here/"receipts.py"))
    cached = receipts["archive"](calc,las,"controls.json")
    assert cached["tests"]==c.stage["passed"]
    assert cached["extended_tests"]==cached["tests"]+cached["boundaries"]["tests"]
    c.stage["historical_controls"]=cached
    print(len(cached["refused"]),"historical core refusals verified",flush=True)
    controls=here/"boundaries"
    fixture=(controls/"replay.lsrk").read_text()
    path=work/"group_control.lsrk"
    path.write_text(calc["code"]()+"\n"+fixture)
    control=json.loads(run(las,"test",path,"--json"))
    c.stage["boundaries"]=cached["boundaries"]
    assert control["ok"] and control["arms"]==c.arms
    assert control["passed"]==cached["boundaries"]["tests"]
    c.stage["historical_action_sweep"]=receipts["archive"](calc,las,"actions/sweep.json")
    c.stage["historical_value_sweep"]=receipts["archive"](calc,las,"value/sweep.json")
    c.stage["linked"]=receipts["current"](calc,c)
    print("live controls refused",len(c.stage["linked"]["controls"]),flush=True)
    c.stage=report["wasm32"]
    c.stage["boundaries"]=json.loads(run("node","oracle/wasm.mjs",wasm(path)))
    assert len(c.stage["boundaries"])==report["rung2"]["boundaries"]["tests"]


faults=None
try:
    main()
except Exception as error:
    report["failures"].append(str(error))
    raise
finally:
    name = {"bench":"baseline", "build":"build", "slice":"slice"}.get(next(iter(mode), ""), "evidence")
    dest = work / ("calc-" + name + ".json")
    work.mkdir(parents=True, exist_ok=True)
    dest.write_text(json.dumps(report, indent=2) + "\n")
    print("report", dest, flush=True)
