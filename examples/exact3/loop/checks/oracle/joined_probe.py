"""Run from the loop root. Stage the lead's graph with no group launches."""
import json, os, shutil, subprocess, sys, tempfile
from pathlib import Path

sys.path.insert(0,"oracle")
import joined

def check(folder):
    shutil.copy("types.lsrk",folder)
    for p in Path("shared").glob("*.lsrk"):
        if not p.stem.endswith("_test"):
            shutil.copy(p,folder)
    shutil.copy("process/vendor/base/digest.lsrk",folder)
    for name in ("text.lsrk","number.lsrk","fields.lsrk"):
        shutil.copy(Path("vendor/base")/name,folder)
    joined.base_module(folder)
    hooks={}
    for row in joined.inventory():
        group=row["group"]
        paths=joined.sources(group)
        if paths:
            hooks[group]=joined.group_source(folder,group,paths)
    assert "checks" in hooks
    result=dict(command="bash check.sh joined",compiler=os.environ["K_PIN"],
                groups=list(hooks),probe=joined.probe(folder,hooks))
    for target,options in [
        ("native",["--static-lib","libloop.a","--emit-abi","abi"]),
        ("wasm32",["--target=wasm32","-o","loop.wasm"])
    ]:
        cmd=[os.environ["LASER"],"build","combined.lsrk","--release","--lean",*options,"--json"]
        data=json.loads(subprocess.check_output(cmd,cwd=folder))
        assert data["ok"] and data["verification_mode"]=="lean4"
        result[target]=dict(approved=data["lean_approved"],residual=data["lean_total"]-data["lean_approved"])
    cmd=[os.environ["LASER"],"test","combined.lsrk","--json"]
    data=json.loads(subprocess.check_output(cmd,cwd=folder))
    assert data["ok"] and data["entry_errors"]==0 and data["passed"]>0
    assert [e["status"] for e in data["entries"]]==["complete"] and len(data["arms"])==3
    result["tests"]=data["passed"]
    result["arms"]=data["arms"]
    subprocess.run(["node","oracle/records.js",folder/"loop.wasm"],check=True)
    result["records_wasm"]=True
    count=int(subprocess.check_output(["node","checks/oracle/direct.cjs",folder/"loop.wasm"]))
    assert count==sum(len(Path("checks/oracle",name+".jsonl").read_bytes().splitlines())
                      for name in ["substitutes","extra"])
    result["checks_vectors"]=count
    return result

if __name__=="__main__":
    with tempfile.TemporaryDirectory() as temp:
        output=json.dumps(check(Path(temp)),indent=2)
    Path("checks/oracle/combined.json").write_text(output+"\n")
    print(output)
