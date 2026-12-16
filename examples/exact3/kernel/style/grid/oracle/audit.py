"""Focused grid build using the lead's workspace, pins, controls and Wasm runner."""
from pathlib import Path
import hashlib, json, os, platform, re, runpy, shutil, statistics, subprocess, sys

grid = Path("grid")
here = grid / "oracle"
sys.path.insert(0, str(Path("oracle").resolve()))
refresh = sys.argv[1:] == ["vectors"]
if refresh:
    sys.argv.pop()
import check as lead
import bypass, writers, challenge

target, work, laser = lead.target, lead.work, lead.laser
run, cargo, report = lead.run, lead.cargo, lead.report
runner = runpy.run_path(str(here / "run.py"))


def prepare(name):
    dest = work / name
    if dest.exists():
        shutil.rmtree(dest)
    root = lead.workspace(name)
    lead.prepare_generator(root)
    crate = root / "kernel/style"
    integrated = name == "integrated"
    if integrated:
        runpy.run_path("calc/oracle/overlay.py")["apply"](root)
        runpy.run_path(str(here / "overlay.py"))["apply"](root)
    runpy.run_path(str(here / "observe.py"))["install"](crate, integrated)
    ex = crate / "examples"
    for src, dst in [("examples.rs", "grid.rs"), ("reference.inc", "grid_reference.inc"),
                     ("cases.txt", "grid_cases.inc")]:
        shutil.copy(here/src, ex/dst)
    return ex


def vectors(name, env=None):
    raw = cargo(name, "run", "-p", "exact-kernel-style", "--example", "grid", env=env)
    path = here/"vectors.txt"
    if refresh and name == "stock":
        path.write_text(raw)
    want = path.read_text()
    if raw != want:
        for i,(a,b) in enumerate(zip(raw.splitlines(),want.splitlines())):
            if a != b:
                raise AssertionError((i,a,b))
        raise AssertionError((len(raw),len(want)))
    return dict(count=len(raw.splitlines()), sha256=hashlib.sha256(raw.encode()).hexdigest())


def suite(name, env):
    result = {}
    for package in ("exact-kernel-style","exact-svg-file"):
        log = cargo(name,"test","-p",package,env=env)
        rows = re.findall(r"test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored; .*? (\d+) filtered out", log)
        assert rows and all(a==b==c=="0" for _,a,b,c in rows),log
        result[package] = sum(int(n) for n,*_ in rows)
        assert result[package]
    print(name,result,flush=True)
    return result


def bindings(src):
    abi = lead.abi
    abi.mkdir(exist_ok=True)
    run(laser,"build",src,"--release","--lean","--emit-abi",abi,"--static-lib",abi/"libstyle.a","--json")
    if not lead.bench:
        bypass.instrument(abi/"style.rs")
        challenge.instrument(abi/"style.rs")
    run("rustc","-O","--edition=2021","--crate-name","laser_style","--crate-type","rlib",
        abi/"style.rs","-Lnative="+str(abi),"-lstatic=style","--out-dir",abi)
    flags = f"-Ldependency={abi} --extern=laser_style={abi}/liblaser_style.rlib"
    return dict(RUSTFLAGS=flags,RUSTDOCFLAGS=flags)


def skipped():
    exe = target/"integrated/release/examples/grid"
    trace = work/"trace"
    trace.unlink(missing_ok=True)
    positive = run(exe,env=dict(KS_TRACE_PATH=str(trace)))
    assert positive == (here/"vectors.txt").read_text()
    called = set(trace.read_text().splitlines())
    sources = ["edges.rs","decode.inc","overlay.py","admit.inc","snapshot.inc","rows.inc"]
    required = set(re.findall(r"(?:k|laser_style)::(ks_(?:style_)?grid_\w+)\(", "\n".join((here/f).read_text() for f in sources)))
    assert required and required <= called, required-called
    refused = []
    for key in sorted(required):
        lead.stage["commands"].append(f"KS_SKIP_K={key} $CARGO_TARGET_DIR/integrated/release/examples/grid")
        proc = subprocess.run([exe],capture_output=True,text=True,env=dict(os.environ,KS_SKIP_K=key),timeout=30)
        assert proc.returncode or proc.stdout!=positive, key
        refused.append(key)
    return refused


def benchmark(env):
    binaries={}
    for folder,flags in (("stock",None),("integrated",env)):
        shutil.copy(here/"bench.rs",work/folder/"kernel/style/examples/grid_bench.rs")
        cargo(folder,"build","-p","exact-kernel-style","--example","grid_bench",env=flags)
        binaries[folder]=target/folder/"release/examples/grid_bench"
    def one(key):
        mac=platform.system()=="Darwin"
        cmd=[shutil.which("time")]+(["-l"] if mac else ["-v"])+[binaries.get(key,binaries["stock"])]
        result=subprocess.run(cmd,capture_output=True,text=True,check=True)
        *answers,last=result.stdout.splitlines()
        ns,checksum,calls=map(int,last.split())
        if mac:
            peak=int(re.search(r"(\d+)\s+maximum resident set size",result.stderr)[1])
        else:
            peak=1024*int(re.search(r"Maximum resident set size \(kbytes\):\s*(\d+)",result.stderr)[1])
        return (answers,checksum,calls),dict(ns=ns,peak_rss_bytes=peak)
    expected,_=one("stock")
    assert one("integrated")[0]==expected
    samples=[]
    for i in range(9):
        order=["stock","integrated","control"]
        if i%2: order.reverse()
        sample={}
        for key in order:
            result,sample[key]=one(key)
            assert result==expected
        print(sample,flush=True)
        samples.append(sample)
    report.update(workload="GridTracks parse, CSS, storage, validity and drop",samples=samples,
                  outputs=expected[0],checksum=expected[1],calls=expected[2],warmup=expected[2]//10)
    for key in ("integrated","control"):
        report[key+"_paired_change_pct"]=statistics.median(
            100*(s[key]["ns"]/s["stock"]["ns"]-1) for s in samples)


def check_powers(body,powers,stage):
    """Compare every binary64 result before cssparser's binary32 narrowing."""
    data="".join("\\x%02x"%b for b in powers)
    test=f"""
@export_abi
fn test_ks_grid_power() -> bool:
	facets fuel
	let expected=b"{data}"
	for i in 0..<801:
		let value=base_m_pow(x: 10.0,y: u32_to_f64(i)-400.0)
		if f64_to_bits(value)!=expected.read_u64_le(8*i): return false
	return true
"""
    source=work/"grid_power.lsrk"
    source.write_text(lead.focus(body+test,test,""))
    info=json.loads(run(laser,"test",source,"--json"))
    assert info["ok"] and info["arms"]==lead.arms and info["passed"]==1
    wasm=work/"grid_power.wasm"
    run(laser,"build",source,"--release","--lean","--target=wasm32","-o",wasm,"--json")
    tests=json.loads(run("node","oracle/wasm.mjs",wasm))
    assert len(tests)==1
    stage["grid_power"].update(arms=info["arms"],wasm=tests,sha256=hashlib.sha256(powers).hexdigest())


def base_snapshot():
    shipped=Path("vendor/base/snapshot")
    current=Path("../../base/snapshot")
    local=max(p for p in shipped.iterdir() if p.name.isdigit())
    latest=max(p for p in current.iterdir() if p.name.isdigit()) if current.is_dir() else local
    manifest=json.loads(Path("oracle/base.json").read_text())
    files={str(p.relative_to(local)):p for p in local.rglob("*") if p.is_file()}
    assert files and files.keys()==manifest.keys()
    for name,path in sorted(files.items()):
        data=path.read_bytes()
        assert hashlib.sha256(data).hexdigest()==manifest[name],name
        assert data==(latest/name).read_bytes(),name
        print(path,"equals base",latest.name,flush=True)
    return dict(snapshot=latest.name,files=manifest)


def check():
    work.mkdir(parents=True,exist_ok=True)
    setup = report["setup"]
    setup["base"] = base_snapshot()
    pin = os.environ.get("LASER_PIN") or os.environ["K_PIN"]
    report["compiler_pin"] = run("git","rev-parse","--verify",pin+"^{commit}").strip()
    if not lead.standalone:
        report["rustc"] = run("rustc","--version").strip()
        assert report["rustc"].split()[1]==os.environ["RUSTUP_TOOLCHAIN"]
        assert report["rust_pin"]
        ex = prepare("stock")
        setup["vectors"] = vectors("stock")
        print("Rust",setup["vectors"],flush=True)
        if refresh:
            return
    body = runner["code"]()
    fixture = runner["tests"]()
    lead.stage = stage = report["rung1"]
    src = work/"style.lsrk"
    src.write_text(runner["integrated"]())
    stage["compiler_sha256"] = hashlib.sha256(Path(laser).read_bytes()).hexdigest()
    stage["sha256"] = hashlib.sha256(src.read_bytes()).hexdigest()
    for arch in ["native64","wasm32"]:
        lead.verify(src,arch)
        print(arch,stage[arch],flush=True)
    env = bindings(src)
    wasm = work/"style.wasm"
    run(laser,"build",src,"--release","--lean","--target=wasm32","-o",wasm,"--json")
    report["wasm32"]["bytes"] = wasm.stat().st_size
    if lead.standalone:
        return
    prepare("integrated")
    if lead.bench:
        benchmark(env)
        return
    lead.stage = stage = report["rung2"]
    replay = work/"replay.lsrk"
    replay.write_text(body+"\n"+fixture)
    result = json.loads(run(laser,"test",replay,"--json"))
    assert result["ok"] and result["arms"]==lead.arms and result["passed"]
    stage.update(arms=lead.arms,passed=result["passed"],vectors=setup["vectors"])
    wasm = work/"replay.wasm"
    run(laser,"build",replay,"--release","--lean","--target=wasm32","-o",wasm,"--json")
    tests = json.loads(run("node","oracle/wasm.mjs",wasm))
    assert len(tests)==stage["passed"]
    report["wasm32"]["tests"] = tests
    print("replay",stage["passed"],flush=True)
    powers=runpy.run_path(str(here/"generated.py"))["generated"](cargo,ex,stage,env)
    check_powers(body,powers,stage)
    lead.stage = third = report["rung3"]
    third["vectors"] = vectors("integrated",env)
    third["stock"] = suite("stock",None)
    third["overlay"] = suite("integrated",env)
    assert third["stock"]==third["overlay"]
    third["skipped_calls"] = skipped()
    third["stock_substitutions_refused"]=challenge.verify(lead,env,third["skipped_calls"])
    lead.stage = stage
    import controls
    stage["refused"]=controls.mutations(lead,body,fixture)
    stage["cursor_controls"]=run("python3","-B","grid/extra/progress.py").splitlines()
    stage["sweeps"]=controls.verify_sweeps(lead)
    print("Refused",len(stage["refused"]),"mutations and",len(third["skipped_calls"]),"binding skips",flush=True)


if __name__=="__main__":
    try:
        check()
    except Exception as e:
        report["failures"].append(repr(e))
        raise
    finally:
        if not (lead.standalone or refresh):
            path = grid/("baseline.json" if lead.bench else "evidence.json")
            path.write_text(json.dumps(report,indent=2)+"\n")
