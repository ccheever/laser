import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shlex
import shutil
import subprocess
import sys
import tempfile
import runpy
from seeds import refuse
sys.path.append(str(Path("../oracle").resolve()))
from replay_result import complete
from render import replay,focused

mode=sys.argv[1] if len(sys.argv)>1 else "all"
if mode not in ("fast","all","portable","bench","replay","k-only","seeds","link","sample"):
    raise SystemExit("expected fast FILE, all, portable, bench, replay, k-only, seeds, link or sample")
target=Path(os.environ["CARGO_TARGET_DIR"]).resolve()
target.mkdir(exist_ok=True,parents=True)
work=Path(tempfile.mkdtemp(dir=target,prefix="driver_"))
laser=os.environ["LASER"]
os.environ["TMPDIR"]=str(work)
src=Path(os.environ.get("RUST_TREE","")).resolve()
report=dict(host=platform.platform(),rust_pin=os.environ.get("EXACT3_PIN"),commands={})
phase="rung1"


def run(*args,cwd=None,check=True):
    line=shlex.join(list(map(str,args))).replace(laser,"$LASER").replace(str(work),"$BUILD").replace(str(target),"$TARGET")
    report["commands"].setdefault(phase,[]).append(line)
    p=subprocess.run(args,cwd=cwd,capture_output=True,text=True)
    if check and p.returncode:
        if len(args)>1 and args[1]=="test":
            for entry in json.loads(p.stdout)["entries"]:
                print(entry["status"],entry["error"],[t for t in entry["tests"] if t["status"]!="passed"][:15])
        print(line,(p.stdout+p.stderr)[-3000:])
        raise RuntimeError(line)
    return p


def predicate():
    s=(src/"session/src/test_driver.rs").read_text()
    helpers=s[s.index("fn edit_distance"):s.index("fn drive(")]+s[s.index("fn format_requests"):s.index("fn run_lines(")]
    clock=s[s.index("let by_ms = arg"):s.index("Event::Clock { by_ms:")]
    (work/"private.inc").write_text(helpers+"fn clock(arg:&str)->Result<f64,&'static str>{"+clock+"Ok(by_ms)}")
    shutil.copyfile("oracle/private.rs",work/"private.rs")
    run("rustc","--edition=2021","-O","private.rs",cwd=work)
    result=run(work/"private").stdout
    private=Path("oracle/private.tsv")
    assert private.read_text()==result
    report["private_vectors"]=len(result.splitlines())
    body=s[s.index("let (actual, expected)"):s.index("if !holds {")]
    (work/"predicate.rs").write_text("""
#[derive(Clone,Copy)]
enum StateComparison { Equal, AtLeast, AtMost, In }
enum LayoutOperand { Points(f64), BoxMeasure {offset:Option<f64>} }
fn reference(pair:bool,n:u32,c:u32,a:f64,b:f64,e:f64,w:f64)->Result<u32,String>{
    let array=[a,b,0.];
    let observed=&array[..n as usize];
    let comparison=[StateComparison::Equal,StateComparison::AtLeast,StateComparison::AtMost,StateComparison::In][c as usize];
    let tolerance=Some(w);
    let value=&if pair {LayoutOperand::BoxMeasure{offset:Some(e)}}else{LayoutOperand::Points(e)};
    """+body.replace("observed.as_slice()","observed")+"""
    let _=sign;
    Ok(u32::from(!holds))
}
""")
    shutil.copyfile(src/"session/src/test_driver_tests.rs",work/"cases.rs")
    shutil.copyfile("oracle/reference.rs",work/"reference.rs")
    run("rustc","--edition=2021","-O","reference.rs",cwd=work)
    v=run(work/"reference").stdout
    frozen=Path("oracle/layout.tsv")
    assert v==frozen.read_text()
    report["vectors"]=len(v.splitlines())


def main():
    global phase
    version=run(laser,"--version").stdout.strip()
    report.update(compiler_pin=re.search("git=(\\w+)",version)[1],rustc=run("rustc","--version").stdout.strip())
    source="\n".join(Path(f).read_text() for f in Path("sources.order").read_text().split())
    for f in Path("vendor/base").glob("*.lsrk"):
        if mode not in ("replay","fast"):
            snap=sorted(Path("../../base/snapshot").glob("[0-9][0-9][0-9]"))[-1]
            assert f.read_bytes()==(snap/f.name).read_bytes()
            report.setdefault("base",{})[f.name]=snap.name
            print(f.name,"matches base",snap.name,flush=True)
        shutil.copyfile(f,work/f.name)
    shutil.copyfile(os.environ.get("SES_DRIVER_TYPES","../types.lsrk"),work/"types.lsrk")
    shared=Path(os.environ.get("SES_DRIVER_TYPES","../types.lsrk")).resolve().parent/"shared"
    shutil.copyfile(shared/"hits.lsrk",work/"hits.lsrk")
    source=source.replace('"../shared/hits.lsrk"','"hits.lsrk"')
    source=source.replace('"../types.lsrk"','"types.lsrk"').replace('"vendor/base/','"')
    impl=work/"session.lsrk"
    impl.write_text(source)
    if mode=="fast":
        name=sys.argv[2]
        tests=focused(name,replay(name))
        suite=work/"suite.lsrk"
        suite.write_text(source+"\n"+tests)
        run(laser,"build",suite,"--lean","--release","--target=wasm32","-o",work/"suite.wasm")
        n=int(run("node","oracle/wasm.js",work/"suite.wasm").stdout)
        assert n==tests.count("pub fn test_") and n>0
        print(n,"focused wasm cases")
        return
    if mode=="seeds":
        print(len(refuse(run,laser,work,source,replay())))
        return
    if mode not in ("replay","fast"):
        report[phase]={}
        for arch in ["native64","wasm32"]:
            data=json.loads(run(laser,"verify",impl,"--lean","--target="+arch,"--json").stdout)
            assert data["ok"] and data["lean_certify_ok"]
            good=data["lean_approved_sites"]
            report[phase][arch]=dict(approved=good,residual=data["lean_total_sites"]-good)
        run(laser,"build",impl,"--lean","--release","--emit-abi",work,"--static-lib",work/"libsession.a")
        run(laser,"build",impl,"--lean","--release","--target=wasm32","-o",work/"session.wasm")
    if mode=="link":
        print(runpy.run_path("oracle/adapter/link.py")["link"](run,laser,work))
        return
    phase="rung2"
    if mode not in ("replay","k-only"):
        predicate()
    if mode=="bench":
        phase="bench"
        for f in ("bench.rs","layout.tsv"):
            shutil.copyfile(Path("oracle")/f,work/f)
        run("rustc","-O","--edition=2021","bench.rs","-Lnative=.","-lstatic=session",cwd=work)
        rows=[list(map(int,line.split())) for line in run(work/"bench").stdout.splitlines()]
        report["bench"]=dict(workload="layout point and gap",calls=rows[0][0],
            input_bytes=rows[0][1],extra_heap_bytes_per_call=[0,0],
            fields=["rust_ns","k_ns","rust_control_ns","checksum"],samples=rows[1:])
        print(json.dumps(report["bench"]))
        Path("bench.json").write_text(json.dumps(report,indent=2)+"\n")
        return
    if mode not in ("k-only","replay"):
        shutil.copyfile("oracle/compare.rs",work/"compare.rs")
        projection=Path("oracle/adapter/driver.rs").read_text()
        emit=projection[projection.index("fn emit("):projection.index("fn msg(")]
        helpers=projection[projection.index("const PAGE:"):projection.index("fn hintable(")]
        helpers+=projection[projection.index("fn scalars("):projection.index("type Issued =")]
        (work/"generated.rs").write_text(Path("oracle/generated.rs").read_text()+"\n"+emit+helpers.replace("65536;","5;"))
        run("rustc","--edition=2021","-O","compare.rs","-Lnative=.","-lstatic=session",cwd=work)
        requested=5000 if mode=="sample" else 1000000
        cases,valid,lossy=map(int,run(work/"compare",str(requested)).stdout.split())
        print(cases,"generated cases per comparison",flush=True)
        if mode=="sample":
            assert cases==requested
            return
        assert cases>=1000000 and 0<valid<cases and 0<lossy<cases
        report["generated"]=dict(each=cases,accepted_clocks=valid,lossy_http=lossy,
            comparisons=["clock","paged clock","paged hint","HTTP","chunked HTTP","layout","measured bits","number","hint","declared","join","equal","hintable","settle","message fields","join fields"])
    suite=work/"suite.lsrk"
    tests=replay(sys.argv[2] if mode=="replay" and len(sys.argv)>2 else None)
    suite.write_text(source+"\n"+tests)
    data=complete(json.loads(run(laser,"test",suite,"--json").stdout),suite)
    assert data["ok"] and data["passed"]==tests.count("pub fn test_")
    assert set(data["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    report[phase]=dict(passed=data["passed"],arms=data["arms"])
    print(report[phase],flush=True)
    if mode=="replay": return
    run(laser,"build",suite,"--lean","--release","--target=wasm32","-o",work/"suite.wasm")
    n=int(run("node","oracle/wasm.js",work/"suite.wasm").stdout)
    assert n==data["passed"]
    report[phase]["wasm"]=n
    if mode=="k-only": return
    report[phase]["rejected"]=refuse(run,laser,work,source,tests)
    print(len(report[phase]["rejected"]),"seeded changes refused",flush=True)
    link=runpy.run_path("oracle/adapter/link.py")
    dest=link["link"](run,laser,work)
    controls=link["skips"](run,dest)
    report[phase]["quote_scalar_cases"]=0x110000-0x800
    report[phase]["adapter_effects"]=controls["effects"]
    report[phase]["skips"]=controls["skipped"]
    report[phase]["substitutions"]=controls["substituted"]
    print(len(report[phase]["skips"]),"skips, substitutions and adapter effects per control",flush=True)
    report["source_hashes"]={f:hashlib.sha256(Path(f).read_bytes()).hexdigest()
        for f in Path("sources.order").read_text().split()+["oracle/adapter/driver.rs","oracle/harvest.rs"]}
    if mode=="portable":
        (target/"driver-portable.json").write_text(json.dumps(report,indent=2)+"\n")
        return
    from integration import environment, packages, finish
    from fingerprint import validate
    validate()
    environment(target)
    phase="stock"
    reference=packages(run,target/"driver_ref",src,None)
    phase="rung3"
    actual=packages(run,target/"driver_k",src,dest)
    finish(report,reference,actual,(src/"session/src/test_driver_tests.rs").read_text())


try:
    main()
finally:
    if os.getenv("DRIVER_KEEP"): print(work)
    else: shutil.rmtree(work)
