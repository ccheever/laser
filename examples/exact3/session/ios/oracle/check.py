from pathlib import Path
import hashlib,json,os,platform,re,shlex,subprocess,sys
env=os.environ
env["CARGO_NET_OFFLINE"]="true"
root=Path.cwd()
work=Path(env["CARGO_TARGET_DIR"]).resolve()/"ios-check"
work.mkdir(exist_ok=True,parents=True)
# Apple uses HOME directly for its prebuilt host lock, staging and cache.
# Keep that and temporary files private. Retain the configured toolchain
# and populated, offline package cache when relocating the test home.
home=work/"home"
home.mkdir(exist_ok=True)
env.setdefault("RUSTUP_HOME",str(Path.home()/".rustup"))
env.setdefault("CARGO_HOME",str(Path.home()/".cargo"))
env["HOME"]=str(home)
env.setdefault("TMPDIR",str(work))
for key in ("CLANG_MODULE_CACHE_PATH","SWIFT_MODULE_CACHE_PATH","XDG_CACHE_HOME"):
    env.setdefault(key,str(home/key))
laser=env["LASER"]
src=work/"ios.lsrk"
mode=sys.argv[1:] or ["check"]
bench=mode==["bench"]
out=Path("bench.json" if bench else "evidence.json")
if mode==["stock-resident"]:
    out=Path("stock-resident.json")
    env["TMPDIR"]=str(work)
report=dict(compiler_pin=env["K_PIN"],rust_pin=env["EXACT3_PIN"],host=platform.platform(),
            rustc=subprocess.check_output(["rustc","--version"],text=True).strip())
phase="rung1"
def run(*args,fail=True,cwd=root):
    testing=args[0]==laser and args[1]=="test"
    if testing: args=(*args,"--native-timeout-ms","3600000")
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
    if testing:
        tests=json.loads(p.stdout)
        entries=tests.get("entries",[])
        assert p.returncode==0 and tests["ok"],(p.stdout+p.stderr)[-1500:]
        assert len(entries)==1 and Path(entries[0]["path"]).resolve()==Path(args[2]).resolve()
        entry=entries[0]
        assert entry["status"]=="complete" and len(entry["tests"])==tests["passed"]>0
        assert all(case["status"]=="passed" for case in entry["tests"])
        log.setdefault("completed",{})[Path(args[2]).name]=tests["passed"]
    return p
def build():
    global phase
    from source import joined
    src.write_text(joined(True))
    plan=work/"iosplan.lsrk"
    plan.write_text(joined(True,True))
    report['plan_sha256']=hashlib.sha256(plan.read_bytes()).hexdigest()
    report["sha256"]=hashlib.sha256(src.read_bytes()).hexdigest()
    for t in ["native64","wasm32"]:
        v=json.loads(run(laser,"verify",src,"--lean","--target="+t,"--json").stdout)
        assert v["ok"] and v["lean_certify_ok"]
        a=v["lean_approved_sites"]
        report[phase][t]=dict(approved=a,residual=v["lean_total_sites"]-a)
    run(laser,"build",src,"--lean","--release","--static-lib",work/"libios.a","--emit-abi",work)
    if not bench:
        for t in ["native64","wasm32"]:
            v=json.loads(run(laser,"verify",plan,"--lean","--target="+t,"--json").stdout)
            assert v["ok"] and v["lean_certify_ok"]
            a=v["lean_approved_sites"]
            report[phase]["plan_"+t]=dict(approved=a,residual=v["lean_total_sites"]-a)
        run(laser,"build",plan,"--lean","--release","--static-lib",work/"libiosplan.a","--emit-abi",work)
        run(laser,"build",plan,"--lean","--release","--target=wasm32","-o",work/"iosplan.wasm")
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
    if mode==["stock-resident"]:
        from stock import resident
        phase="stock_resident"
        if not resident(run,report.setdefault(phase,{})):
            raise RuntimeError("Unmodified resident test failed, see stock-resident.json")
        return
    build()
    save()
    if mode==["k-only"]:
        from combined import audit
        audit(run,report,work,laser,True)
        return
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
    harvest,plans=run(*args,cwd=workspace).stdout.split("// PLAN\n")
    plan_vectors=Path("oracle/plan.txt")
    if mode==["capture"]: plan_vectors.write_text(plans)
    assert plans==plan_vectors.read_text(),"plan vectors changed"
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
    plan_suite=work/"plan-suite.lsrk"
    plan_wasm=work/"plan-suite.wasm"
    plan_suite.write_text((work/"iosplan.lsrk").read_text()+plans)
    plan=json.loads(run(laser,"test",plan_suite,"--json").stdout)
    assert plan["ok"] and plan["arms"]==v["arms"] and plan["passed"]==plans.count("pub fn test_")>0
    run(laser,"build",plan_suite,"--target=wasm32","--release","--lean","-o",plan_wasm)
    assert int(run("node","oracle/wasm.js",plan_wasm).stdout.split()[-1])==plan["passed"]
    report[phase]["plan_vectors"]=plan["passed"]
    report[phase]["plan_wasm"]=plan["passed"]
    from seeds import mutants,changes
    seeds=work/"mutated.lsrk"
    seeds.write_text(mutants(body,data))
    run(laser,"build",seeds,"--target=wasm32","--release","--lean","-o",work/"mutated.wasm")
    run("node","oracle/refuse.js",work/"mutated.wasm",str(len(changes)))
    report[phase]["rejected"]=list(changes)
    faulty=work/"badplan.lsrk"
    fault=work/"badplan.wasm"
    before,after="if not publish:","if publish:"
    faulty.write_text(plan_suite.read_text().replace(before,after))
    run(laser,"build",faulty,"--target=wasm32","--release","--lean","-o",fault)
    check=run("node","oracle/wasm.js",fault,fail=False)
    assert check.returncode and "laser_test_ios_plan_" in check.stderr
    report[phase]["rejected"].append(["plan",before,after,"plan_0"])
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
