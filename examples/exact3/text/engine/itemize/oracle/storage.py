from pathlib import Path
import sys
import os
import json
sys.path.insert(0,str(Path(__file__).resolve().parents[2]/"oracle"))
from run import run, scratch, here, laser, test, commands
from groups import fragment, members
import runpy

group = Path(__file__).resolve().parents[1]
plan = runpy.run_path(str(group/"oracle/stage.py"))

def assembly():
    layout=[here/"vendor/layout/shared.lsrk"]
    shared=[here/"shared"/(module+".lsrk") for module in ["runs","safety","shape_wait","columns","levels"]]
    files=layout+[here/path for path in plan["support"]]+shared+[group/p for f in ("join.txt","native.txt") for p in (group/f).read_text().splitlines() if f=="join.txt" or p=="storage.lsrk"]
    return "\n".join(fragment(p) for p in files)+"\n"

def check():
    source=assembly()
    body=(group/"oracle/arena.lsrk").read_text()+(group/"oracle/limits.lsrk").read_text()
    passed=test(source+body,"arenas")
    checks={}
    for target in ("native64","wasm32"):
        result=json.loads(run(laser,"verify","arenas.lsrk","--target="+target,"--lean","--json"))
        assert result["ok"] and result["lean_certify_ok"] and result["counterexamples"]==0
        n=result["lean_approved_sites"]
        checks[target]=dict(approved=n,residual=result["lean_total_sites"]-n)
        output=["--emit-abi","storage"] if target=="native64" else ["-o","replay.wasm"]
        run(laser,"build","arenas.lsrk","--target="+target,"--release","--lean",*output)
    wasm=int(run("node",here/"oracle/wasm.mjs"))
    assert wasm==passed
    return dict(passed_per_arm=passed,wasm=wasm,lean=checks)

if __name__=="__main__": print(check())
