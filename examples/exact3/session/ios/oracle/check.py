from pathlib import Path
import hashlib,json,os,platform,re,shlex,subprocess,sys
env=os.environ
root=Path.cwd()
work=Path(env["CARGO_TARGET_DIR"]).resolve()/"ios-check"
work.mkdir(exist_ok=True,parents=True)
laser=env["LASER"]
src=work/"ios.lsrk"
mode=sys.argv[1:] or ["check"]
bench=mode==["bench"]
out=Path("bench.json" if bench else "evidence.json")
report=dict(compiler_pin=env["K_PIN"],rust_pin=env["EXACT3_PIN"],host=platform.platform(),
            rustc=subprocess.check_output(["rustc","--version"],text=True).strip())
phase="rung1"
def run(*args,fail=True,cwd=root):
    cmd=shlex.join(map(str,args)).replace(str(work),"$WORK").replace(laser,"$LASER")
    log=report.setdefault(phase,{})
    log.setdefault("commands",[]).append(cmd)
    p=subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True)
    if p.returncode and fail:
        log["failure"]=(p.stdout+p.stderr)[-4000:]
        raise RuntimeError(cmd+"\n"+log["failure"])
    return p
def build():
    global phase
    from source import joined
    src.write_text(joined(True))
    report["sha256"]=hashlib.sha256(src.read_bytes()).hexdigest()
    for t in ["native64","wasm32"]:
        v=json.loads(run(laser,"verify",src,"--lean","--target="+t,"--json").stdout)
        assert v["ok"] and v["lean_certify_ok"]
        a=v["lean_approved_sites"]
        report[phase][t]=dict(approved=a,residual=v["lean_total_sites"]-a)
    run(laser,"build",src,"--lean","--release","--static-lib",work/"libios.a","--emit-abi",work)
    env["IOS_ABI"]=str(work/"ios.rs")
    run(laser,"build",src,"--lean","--release","--target=wasm32","-o",work/"ios.wasm")
def expiry():
    pool=(Path(env["RUST_TREE"])/"session/ios/src/pool.rs").read_text()
    # Compile the private method verbatim in isolation, with just its input field.
    template=pool[pool.index("const IDLE_MS"):pool.index("const LOCK_WAIT")]
    template+="struct Row { idle:u64 }\nstruct Pool;\nimpl Pool {\n"
    template+=pool[pool.index("    fn expired("):pool.index("    fn boot(")]+"}\n"
    harness=Path("oracle/expiry.rs").read_text()
    if bench: harness=harness.split("fn main()")[0]+Path("oracle/bench.rs").read_text()
    path=work/"expiry.rs"
    path.write_text(template+harness)
    exe=work/"expiry"
    link=["-Lnative="+str(work),"-lstatic=ios"] if bench else []
    run("rustc","--edition=2021","-O",path,*link,"-o",exe)
    if not bench: return run(exe).stdout
    for side in ["rust","k","paired"]:
        mac=sys.platform=="darwin"
        p=run("/usr/bin/time","-l" if mac else "-v",exe,side)
        rss=int(re.search(r"(\d+)\s+maximum resident" if mac else r"Maximum resident set size .*?:\s*(\d+)",p.stderr)[1])
        report[phase][side]=dict(max_rss_bytes=rss if mac else rss*1024,raw=p.stdout.splitlines())
        print(side,report[phase][side])
def test(body,vectors):
    suite=work/"suite.lsrk"
    suite.write_text(body+"\n"+vectors)
    return run(laser,"test",suite,"--json",fail=False)
def main():
    global phase
    build()
    if mode==["k-only"]: return
    phase="baseline" if bench else "rung2"
    data=expiry()
    if bench: return
    frozen=Path("oracle/vectors.txt")
    if mode==["capture"]: frozen.write_text(data)
    assert data==frozen.read_text(),"Rust oracle changed"
    body=src.read_text()
    private=Path("oracle/private.lsrk").read_text()
    data+=private
    p=test(body,data)
    if p.returncode: raise RuntimeError(p.stdout+p.stderr)
    v=json.loads(p.stdout)
    assert v["ok"] and v["passed"]==data.count("pub fn test_")>0
    assert set(v["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    report[phase].update(vectors=v["passed"]-private.count("pub fn test_"),private=private.count("pub fn test_"),arms=v["arms"],rejected=[])
    wasm=work/"suite.wasm"
    run(laser,"build",work/"suite.lsrk","--target=wasm32","--release","--lean","-o",wasm)
    count=int(run("node","oracle/wasm.js",wasm).stdout.split()[-1])
    assert count==v["passed"]
    report[phase]["wasm"]=count
    for before,after in [(">=600000",">600000"),("if released: return 0","if released: return 1")]:
        assert body.count(before)==1
        m=test(body.replace(before,after),data)
        assert m.returncode and json.loads(m.stdout)["failed"]>0
        report[phase]["rejected"].append([before,after])
    report["rung3"]=dict(commands=[],passed=0)
    print(v["passed"],"three-arm tests")
try:
    main()
    report["ok"]=True
except Exception as error:
    report.update(ok=False,error=str(error)[-4000:])
    raise
finally:
    if mode!=["k-only"]: out.write_text(json.dumps(report,indent=2)+"\n")
