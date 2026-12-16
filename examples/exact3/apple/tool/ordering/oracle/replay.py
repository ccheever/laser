"""Join only in scratch. The lead uses the same production order."""
from pathlib import Path
import json,os,re,subprocess,shutil

work=Path(os.environ["TMPDIR"]).resolve()
laser=os.environ["LASER"]
commands=[]

def run(*args,cwd=work,log=None):
    cmd=list(map(str,args))
    pretty=" ".join(cmd).replace(str(laser),"laser").replace(str(work),"$WORK").replace(str(Path.cwd()),".")
    commands.append(pretty)
    print(pretty,flush=True)
    env=os.environ.copy()
    if args[0]==laser and env.get("AT_SDKROOT"): env["SDKROOT"]=env["AT_SDKROOT"]
    result=subprocess.run(cmd,cwd=cwd,env=env,text=True,capture_output=True)
    if log: (work/log).write_text(result.stdout+result.stderr)
    if result.returncode:
        raise RuntimeError(result.stdout[-1500:]+result.stderr[-1800:])
    return result.stdout

def compiled(name,*flags):
    text=run(laser,"build",name+".lsrk","--release","--lean",*flags,log=name+".build")
    ok,total=map(int,(re.search(r"LEAN (\d+)/(\d+)",text) or re.search(r"(\d+)/(\d+) CheckIr",text)).groups())
    return dict(command=commands[-1],approved=ok,residual=total-ok)

def production():
    return "\n".join(Path(p).read_text() for p in Path("order").read_text().splitlines())+"\n"

def library():
    (work/"ordering.lsrk").write_text(production())
    return compiled("ordering","--static-lib","libordering.a","--emit-abi","abi")

def complete(status,name):
    assert status["test_report_version"]==2 and not status["entry_errors"]
    entry,=status["entries"]
    assert entry["path"]==name+".lsrk" and entry["status"]=="complete" and not entry["error"]
    assert all(t["status"] in ("passed","failed") for t in entry["tests"])
    return entry["tests"]

def native(name,body):
    (work/(name+".lsrk")).write_text(body)
    status=json.loads(run(laser,"test",name+".lsrk","--json","--pilot-fuel","50000000",log=name+".test"))
    names=re.findall(r"^(?:pub )?fn (test_\w+)",body,re.M)
    assert sorted(t["name"] for t in complete(status,name) if t["status"]=="passed")==sorted(names)
    count=len(names)
    assert count and status["ok"] and status["passed"]==count and status["failed"]==0 and status["fuel_exhausted"]==0
    assert status["arms"]==["native-o3","native-asan-ubsan","pilot"]
    del status["elapsed_ms"]
    return dict(command=commands[-1],**status)

def portable(name,body,count):
    body=body.replace("pub fn test_","@export_abi\npub fn test_")
    unit=name+"_portable"
    (work/(unit+".lsrk")).write_text(body)
    result=compiled(unit,"--target=wasm32","-o",unit+".wasm")
    out=run("node",Path("oracle/wasm.js").resolve(),unit+".wasm",str(count),log=unit+".node")
    return dict(build=result,command=commands[-1],passed=int(out.split()[0]))

def cases():
    return production()+"\n".join(Path("oracle/"+p+".lsrk").read_text() for p in ["private","frames","stage_tests","vectors","map_tests"])

def replay(name,body):
    status=native(name,body)
    result=dict(native=status,wasm=portable(name,body,status["passed"]))
    (work/(name+".json")).write_text(json.dumps(result,indent=2))
    return result

if __name__=="__main__":
    print(replay("cases",cases()))
    print(replay("fixtures",(work/"fx.lsrk").read_text()))
