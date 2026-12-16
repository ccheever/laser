"""Independently build and replay one auxiliary target with its original Rust methods."""
import os,re,sys,json,hashlib,subprocess,tempfile,shutil
from pathlib import Path as P
name=sys.argv[1]
mutating="mutant" in sys.argv
limited="quick" in sys.argv
env=os.environ.copy()
target=P(env["CARGO_TARGET_DIR"]).resolve()
out=target/"tiny"/"pictures"
work=P(tempfile.mkdtemp(dir=out)) if mutating else out/name
work.mkdir(exist_ok=True)
env["TMPDIR"]=str(work)
env["N"]="5600" if limited or mutating else "1000000"
log=[]
def run(*args,bad=False):
    cmd=" ".join(map(str,args))
    for k,v in [(str(work),"$EXT"),(env["LASER"],"$LASER"),(env["RUST_TREE"],"$RUST_TREE")]:
        cmd=cmd.replace(k,v)
    print(cmd,flush=True)
    r=subprocess.run(args,env=env,text=True,capture_output=True)
    log.append([cmd,r.returncode])
    if (r.returncode==0)==bad:
        raise RuntimeError(r.stdout[-1500:]+r.stderr[-2500:])
    return r.stdout or r.stderr
def build():
    src=P(name+".lsrk").read_text()
    original=P(env["RUST_TREE"])/"game/native/pictures/tests"
    if name=="trace":
        fn=P("pictures.lsrk").read_text()
        src="@export_abi\npub fn gnp_fault"+fn.split("pub fn gnp_fault")[1]+"\n"+src
        raw=(original/"window_loss/schedules.rs").read_text()
        (work/"methods.rs").write_text(raw[raw.index("#[derive"):raw.index("type Record =")])
        (work/"law.rs").write_text(raw[raw.index("impl Trace {\n    fn law"):raw.index("#[test]")])
        env.update(TINY_SCHEDULE=str(work/"methods.rs"),TINY_LAW=str(work/"law.rs"))
    if name=="window":
        raw=(original/"window_loss.rs").read_text()
        part=raw[raw.index("fn extent("):raw.index("mod screen {")]
        (work/"attach.rs").write_text(part)
        env["TINY_ATTACH"]=str(work/"attach.rs")
    path=work/(name+".lsrk")
    path.write_text(src)
    abi=work/"abi"
    abi.mkdir(exist_ok=True)
    laser=env["LASER"]
    result=run(laser,"build",path,"--release","--lean","--emit-abi",abi,"--static-lib",work/("lib"+name+".a"))
    m=re.search(r"(\d+)/(\d+) CheckIr sites approved by Lean(?:, (\d+) residual)?",result)
    approved,sites,residual=map(int,m.groups("0"))
    env["TINY_ABI"]=str(abi/(name+".rs"))
    rs=P("oracle")/(name+".rs")
    exe=work/"compare"
    run("rustc","--edition=2021","-O","-C","overflow-checks=yes","--cfg","linked",rs,"-L","native="+str(work),"-l","static="+name,"-o",exe)
    rows=run(exe).splitlines()
    count=int(rows.pop())
    if name=="window":
        generated="\n".join(rows)+"\n"
        vectors=P("oracle/attach.lsrk")
        if "record" in sys.argv and not vectors.exists(): vectors.write_text(generated)
        assert generated==vectors.read_text()
    assert count==int(env["N"])
    if mutating or limited: return
    tests=work/"cases.lsrk"
    tests.write_text(src+("\n"+generated if name=="window" else "")+"\n"+P("oracle/"+name+".lsrk").read_text())
    wasm=work/"cases.wasm"
    run(laser,"build",tests,"--release","--lean","--target=wasm32","-o",wasm)
    total=int(run("node","../../web/store/oracle/replay.mjs",wasm))
    report=json.loads(run(laser,"test",tests,"--json","--native-timeout-ms","3600000"))
    assert report["ok"] and report["failed"]==0 and total==report["passed"]>0
    assert len(report["entries"])==1 and report["entries"][0]["status"]=="complete"
    assert P(report["entries"][0]["path"]).resolve()==tests
    summary=dict(commands=log,lean_approved=approved,sites=sites,residual=residual,generated=count,
                 laser_test=total,wasm=total,arms=report["arms"],sha256=hashlib.sha256(tests.read_bytes()).hexdigest())
    p=out/"evidence.json"
    e=json.loads(p.read_text())
    assert env["K_PIN"]==e["laser_pin"] and env["EXACT3_PIN"]==e["rust_pin"]
    e[name]=summary
    p.write_text(json.dumps(e,indent=2)+"\n")
    print(summary)
try: build()
finally:
    if mutating: shutil.rmtree(work)
