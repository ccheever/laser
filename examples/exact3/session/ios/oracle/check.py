from pathlib import Path
import hashlib,json,os,platform,re,shlex,subprocess,sys
env=os.environ
env["CARGO_NET_OFFLINE"]="true"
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
    cmd=cmd.replace(str(Path(env["CARGO_TARGET_DIR"]).resolve()),"$CARGO_TARGET_DIR")
    if cwd!=root: cmd="(cd $WORK/workspace && "+cmd+")"
    print(cmd,flush=True)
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
    from linked import prepare
    from workspace import workspace,config
    args=prepare()
    lib=run("cargo","build",*config,"-p","exact-session-ios","--lib","--message-format=json",cwd=workspace)
    (work/"cargo.jsonl").write_text(lib.stdout)
    harvest=run(*args,cwd=workspace).stdout
    linked=Path("oracle/linked.txt")
    if mode==["capture"]: linked.write_text(harvest)
    assert linked.read_text()==harvest,"linked Rust oracle changed"
    data+=harvest
    report[phase]["linked_vectors"]=harvest.count("pub fn test_")
    report[phase]["stress"]=json.loads(run("python3","-B","oracle/fuzz.py").stdout)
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
    from seeds import mutants,changes
    seeds=work/"mutated.lsrk"
    seeds.write_text(mutants(body,data))
    run(laser,"build",seeds,"--target=wasm32","--release","--lean","-o",work/"mutated.wasm")
    run("node","oracle/refuse.js",work/"mutated.wasm",str(len(changes)))
    report[phase]["rejected"]=changes
    print(v["passed"],"three-arm tests",flush=True)
    save()
    phase="rung3"
    from runtime import integrated
    integrated(run,report.setdefault(phase,{}))

def save():
    if mode!=["k-only"]: out.write_text(json.dumps(report,indent=2)+"\n")
try:
    main()
    report["ok"]=True
except Exception as error:
    report.update(ok=False,error=str(error)[-4000:])
    raise
finally:
    save()
