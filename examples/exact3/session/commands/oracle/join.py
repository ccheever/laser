"""Use the lead's real assembler in scratch without writing group-level reports."""
import os, sys, tempfile, subprocess, json, hashlib
from render import replay
from pathlib import Path
sys.path.insert(0,str(Path("../oracle").resolve()))
from combined import assemble
from suite import replay_source

def joined():
    target=Path(os.environ["CARGO_TARGET_DIR"]).resolve()
    caller=Path.cwd()
    report={}
    with tempfile.TemporaryDirectory(dir=target,prefix="cli_join_") as folder:
        dest=Path(folder)
        try:
            os.chdir("..")
            groups=["archive","waits","transport","driver","inspect","commands"]
            assemble(groups,dest,report)
        finally:
            os.chdir(caller)
        env=dict(os.environ,TMPDIR=folder)
        for arch in ("native64","wasm32"):
            args=[os.environ["LASER"],"build","session.lsrk","--release","--lean","--target="+arch]
            args+=["-o","session.wasm"] if arch=="wasm32" else ["--static-lib","libsession.a"]
            p=subprocess.run(args,env=env,cwd=dest,capture_output=True,text=True)
            print(arch,p.returncode,(p.stdout+p.stderr)[:1500],flush=True)
            if p.returncode: raise RuntimeError(p.stderr[-2000:])
            report[arch]=dict(command=["$LASER"]+args[1:],summary=p.stdout.splitlines()[:1])
        tests=replay()+"\n"+Path("oracle/links.lsrk").read_text()
        path=dest/"suite.lsrk"
        path.write_text(replay_source(dest)+"\n"+tests)
        commands=[]
        def run(*args):
            args=[str(a) for a in args]
            commands.append([a.replace(os.environ["LASER"],"$LASER").replace(str(caller),"$GROUP") for a in args])
            p=subprocess.run(args,env=env,cwd=dest,capture_output=True,text=True)
            if p.returncode:
                print(p.stdout[:1200],p.stderr[:1200])
                p.check_returncode()
            return p.stdout
        laser=os.environ["LASER"]
        r=json.loads(run(laser,"test","suite.lsrk","--pilot-fuel","300000000","--json"))
        assert r["ok"] and not r["fuel_exhausted"]
        assert [(e["path"],e["status"]) for e in r["entries"]]==[("suite.lsrk","complete")]
        assert set(r["arms"])=={"native-o3","native-asan-ubsan","pilot"}
        assert r["passed"]==tests.count("pub fn test_")
        run(laser,"build","suite.lsrk","--release","--lean","--target=wasm32","-o","suite.wasm")
        wasm=int(run("node",caller/"oracle/wasm.js","suite.wasm"))
        assert r["passed"]==wasm
        test=dict(commands=commands,arms=r["arms"],passed=r["passed"],wasm=wasm,
                  sha256=hashlib.sha256(path.read_bytes()).hexdigest())
        print(test,flush=True)
    return dict(tests=test,groups=groups,compiler=os.environ["K_PIN"],sha256=report["sha256"],
                native=report["native64"],wasm=report["wasm32"])

if __name__=="__main__":
    Path("joined.json").write_text(json.dumps(joined(),indent=2)+"\n")
