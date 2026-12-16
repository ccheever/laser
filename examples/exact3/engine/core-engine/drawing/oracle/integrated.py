"""Run unmodified tests. Keep a failed target alongside the independent results."""
from adapter.install import install
import os
from pathlib import Path
import re
import subprocess


def failed_cases(text):
    return sorted(re.findall(r"^test (\S+)(?: - should panic)? \.\.\. FAILED",text,re.M))


def suite(tree,work,label,args,stock=False):
    cmd=["cargo","test","--offline","--locked","--no-fail-fast",*args]
    if stock:
        cmd[2:2]=["--target-dir",str(work/"stock"),"--config",'profile.dev.package."*".opt-level=0']
    env=dict(os.environ,CE_DRAW_TRACE="1")
    proc=subprocess.run(cmd,cwd=tree,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,env=env)
    text=proc.stdout.replace(str(tree.resolve()),"$TREE").replace(str(work),"$TMPDIR")
    (work/(label+".log")).write_text(text)
    counts=re.findall(r"test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored",text)
    entry=dict(command=" ".join(cmd).replace(str(work),"$TMPDIR"),exit=proc.returncode,
               passed=sum(int(v[0]) for v in counts),failed=sum(int(v[1]) for v in counts),
               ignored=sum(int(v[2]) for v in counts))
    if proc.returncode:
        entry["errors"]=re.findall(r"^error\[.*?(?=\n\n)",text,re.M|re.S) or []
        entry["failed_cases"]=failed_cases(text)
        entry["diagnostics"]=sorted(set(re.findall(r"panicked at [^\n]+:\n([^\n]+)",text)))
        if not (entry["errors"] or entry["diagnostics"]):
            entry["output"]=text[-1500:]
    reached=sorted(set(re.findall(r'CE_K Some\("([^"]+)"\)',text)))
    if reached: entry["motion_calls"]=reached
    canvas=re.findall(r'test ((?:canvas::|drawing::)\S+) \.\.\. ok',text)
    if canvas: entry["canvas_tests"]=sorted(canvas)
    print(label,proc.returncode,counts,flush=True)
    return entry


def check(rust,work,abi,features):
    results={}
    engine=["-p","exact-core-engine",*features]
    motion=["--test","motion_press_keyframes","--","--nocapture","--test-threads=1"]
    results["reference_motion"]=suite(rust,work,"reference_motion",engine+motion,True)
    results["reference_library"]=suite(rust,work,"reference_library",engine+["--lib"],True)
    results["reference_contract"]=suite(rust,work,"reference_contract",engine+["--test","contract"],True)
    results["reference_engine"]=suite(rust,work,"reference_engine",engine,True)
    from reference_apple import control
    results["reference_apple"]=control()
    tree=install(rust,work,abi)
    for name,args in [
        ("motion",engine+motion),
        ("library",engine+["--lib"]),
        ("engine",engine),
        ("worker",["-p","exact-engine-worker","--features","exact-core-engine/canvas-draw,exact-core-engine/development"]),
        ("apple",["-p","exact-apple-session","--features","canvas-draw","--lib"]),
    ]:
        results[name]=suite(tree,work,name,args)
    results["passed"]=all(x["exit"]==0 and x["passed"]>0 for x in results.values())
    results["motion_reached"]=len(results["motion"].get("motion_calls",[]))==results["motion"]["passed"]==7
    results["passed"] &= results["motion_reached"]
    # Stock failures remain visible. Refuse any additional, missing or
    # unaccounted failure, including a different compiler diagnostic.
    def signature(entry):
        return tuple(entry.get(k,[]) for k in ("exit","passed","failed","ignored","failed_cases","errors","diagnostics"))
    def accounted(entry):
        if entry["exit"]==0: return entry["passed"]>0
        return bool(entry["failed"] or entry["errors"]) and len(entry["failed_cases"])==entry["failed"]
    results["stock_matches"]={name:accounted(results[name]) and
        signature(results[name])==signature(results["reference_"+name])
        for name in ("motion","library","engine","apple")}
    results["parity"]=all(results["stock_matches"].values()) and results["motion_reached"] and (
        results["worker"]["exit"]==0 and results["worker"]["passed"]>0 and
        results["reference_contract"].get("errors",[])==results["engine"].get("errors",[]))
    os.environ["CE_PROBE_BINDINGS"]="1"
    try:
        tree=install(rust,work,abi)
        os.environ["CE_DRAW_SKIP"]="1"
        negative=suite(tree,work,"bypass",engine+["--lib","drawing::"])
        results["bypass"]=negative
        results["bypass_refused"]=negative["exit"]!=0 and negative["failed"]>0
    finally:
        os.environ.pop("CE_DRAW_SKIP",None)
        os.environ.pop("CE_PROBE_BINDINGS")
    return results

def dependencies(work,abi,run,laser,source):
    dep=work/"deps.lsrk"
    dep.write_text(source)
    result={}
    for arch in ("native64","wasm32"):
        args=["--lean","--release","--target="+arch]
        flags=["--emit-abi",abi,"--static-lib",abi/"libdeps.a"] if arch=="native64" else ["-o",work/"deps.wasm"]
        import json
        stats=json.loads(run([laser,"verify",dep,"--lean","--target="+arch,"--json"]))
        assert stats["lean_certify_ok"] and stats["ok"]
        run([laser,"build",dep,*args,*flags])
        approved,total=stats["lean_approved_sites"],stats["lean_total_sites"]
        result[arch]=dict(approved=approved,residual=total-approved,command="laser build deps.lsrk "+" ".join(args))
    return result
