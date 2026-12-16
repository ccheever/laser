"""Focused roles check. Reuse the lead's workspace, compiler and test report checks."""
import hashlib, json, os, re, runpy, shutil, subprocess, sys
from pathlib import Path

here = Path("roles/oracle")
mode = sys.argv[1:]
assert mode in ([], ["build"], ["bench"], ["harvest"], ["slice"], ["joined"])
sys.argv[1:] = []
sys.path.insert(0, str(Path("oracle").resolve()))
import check as c
import bypass
evidence=runpy.run_path(str(here/"evidence.py"))

c.work = c.target / "roles"
work = c.work
work.mkdir(parents=True, exist_ok=True)
abi = work/"abi"
runner = runpy.run_path(str(here/"linked.py"))
report = c.report
report.pop("crate_rung3")
run = c.run
cargo = c.cargo
laser = c.laser

def workspace(name):
    if (work/name).exists():
        shutil.rmtree(work/name)
    package = c.workspace(name)/"kernel/style"
    with (package/"Cargo.toml").open("a") as f:
        f.write('\n[dev-dependencies]\nlibm = "=0.2.16"\nserde = { version = "1.0", features = ["derive"] }\nserde_json = "1.0"\n')
    ex = package/"examples"
    ex.mkdir()
    shutil.copy(here/"reference.inc", ex/"roles_reference.inc")
    shutil.copy(here/"examples.rs", ex/"roles.rs")
    return ex

def vectors(name, env=None):
    raw = cargo(name,"run","-p","exact-kernel-style","--example","roles",env=env)
    path = here/"vectors.txt"
    if mode==["harvest"]:
        assert name=="stock"
        path.write_text(raw)
    ref = path.read_text()
    if raw!=ref:
        for i,(a,b) in enumerate(zip(raw.splitlines(),ref.splitlines())):
            if a!=b: raise AssertionError((name,i,a,b))
        raise AssertionError((len(raw),len(ref)))
    c.stage[name+"_vectors"] = dict(count=len(raw.splitlines()),sha256=hashlib.sha256(raw.encode()).hexdigest())
    print(name, len(raw.splitlines()), "vectors",flush=True)

def production(body):
    c.stage=report["rung1"]
    src=work/"roles.lsrk"
    src.write_text(body)
    c.stage["sha256"]=hashlib.sha256(body.encode()).hexdigest()
    c.stage["compiler_sha256"]=hashlib.sha256(Path(laser).read_bytes()).hexdigest()
    if abi.exists(): shutil.rmtree(abi)
    abi.mkdir()
    c.verify(src,"native64")
    run(laser,"build",src,"--release","--lean","--emit-abi",abi,"--static-lib",abi/"libroles.a","--json")
    c.stage=report["wasm32"]
    c.verify(src,"wasm32")
    run(laser,"build",src,"--release","--lean","--target=wasm32","-o",work/"roles.wasm","--json")
    print("Lean",report["rung1"]["native64"],c.stage["wasm32"],flush=True)

def replay(body):
    c.stage=report["rung2"]
    src=work/"replay.lsrk"
    src.write_text(body+"\n"+runner["tests"]()+"\n"+"\n".join(p.read_text() for p in sorted((here/"extra").glob("*.lsrk"))))
    result=json.loads(run(laser,"test",src,"--json"))
    assert result["arms"]==c.arms
    c.stage.update(arms=c.arms,passed=result["passed"])
    c.stage=report["wasm32"]
    run(laser,"build",src,"--release","--lean","--target=wasm32","--wasm-ld-arg=-zstack-size=262144","-o",work/"replay.wasm","--json")
    c.stage["tests"]=json.loads(run("node","oracle/wasm.mjs",work/"replay.wasm"))
    assert len(c.stage["tests"])==result["passed"]
    print(result["passed"],"replays on three arms and Wasm",flush=True)

def bindings():
    if mode!=["bench"]: bypass.instrument(abi/"roles.rs")
    run("rustc","-O","--edition=2021","--crate-name","laser_style","--crate-type","rlib",
        abi/"roles.rs","-Lnative="+str(abi),"-lstatic=roles","--out-dir",abi)
    flags=f"-Ldependency={abi} --extern=laser_style={abi}/liblaser_style.rlib"
    return dict(RUSTFLAGS=flags,RUSTDOCFLAGS=flags)

def suites(name, env=None):
    totals={}
    for package in ("exact-kernel-style","exact-svg-file"):
        trace=work/(package+".calls")
        trace.write_text("")
        opts=dict(env,KS_TRACE_PATH=str(trace)) if env else None
        log=cargo(name,"test","-p",package,"--","--nocapture",env=opts)
        rows=re.findall(r"test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored; .*? (\d+) filtered out",log)
        assert rows and all(a==b==d=="0" for _,a,b,d in rows),log
        totals[package]=sum(int(r[0]) for r in rows)
        assert totals[package]>0
        if env:
            calls=sorted(set(trace.read_text().splitlines()))
            assert calls,package
            c.stage.setdefault("bindings",{})[package]=calls
    c.stage[name]=totals
    print(name,totals,flush=True)
    return totals

def check():
    report["compiler_pin"]=run("git","rev-parse","--verify",os.environ["LASER_PIN"]+"^{commit}").strip()
    report["setup"]["base"]=evidence["validate"]()
    if mode==["joined"]:
        body=runner["code"]()
        replay(body)
        c.stage=report["rung2"]
        evidence["mutations"](c,runner)
        stage=c.stage
        result=dict(tests=stage["passed"],arms=stage["arms"],
                    refused=list(stage["mutations"]["refused"]),commands=stage["commands"],
                    unit_sweeps=stage["unit_sweeps"])
        (here.parent/"joined.json").write_text(json.dumps(result,indent=2)+"\n")
        return
    if mode!=["build"]:
        report["rustc"]=run("rustc","--version").strip()
        assert report["rustc"].split()[1]==os.environ["RUSTUP_TOOLCHAIN"] and report["rust_pin"]
        ex=workspace("stock")
        if mode!=["bench"]: vectors("stock")
        if mode==["harvest"]: return
    body=runner["code"]()
    production(body)
    if mode==["build"]: return
    if mode!=["bench"]: replay(body)
    if mode==["slice"]: return
    c.stage=report["rung3"]
    env=bindings()
    workspace("integrated")
    runpy.run_path(str(here/"overlay.py"))["apply"](work/"integrated")
    controls=runpy.run_path(str(here/"controls.py"))
    if mode!=["bench"]: sites=controls["inject"](work/"integrated")
    if mode==["bench"]:
        runpy.run_path(str(here/"timing.py"))["bench"](c,env)
        return
    vectors("integrated",env)
    c.stage["skipped_calls"]=runpy.run_path(str(here/"controls.py"))["audit"](c)
    c.stage["after_calls"]=controls["after"](c,sites)
    assert suites("stock")==suites("integrated",env)
    c.stage=report["rung2"]
    runpy.run_path(str(here/"generated.py"))["generated"](cargo,ex,c.stage,env)
    evidence["mutations"](c,runner)

if __name__=="__main__":
    try:
        check()
    except Exception as e:
        report["failures"].append(repr(e))
        raise
    finally:
        if mode in ([],["bench"],["slice"]):
            path=Path("roles")/("baseline.json" if mode==["bench"] else "evidence.json")
            path.write_text(json.dumps(report,indent=2)+"\n")
