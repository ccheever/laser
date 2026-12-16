"""Check the published sibling graph unchanged, independently of the owner joins."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys

flow=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(flow.parent/"oracle"))
from test_report import checked

scratch=Path(os.environ["TMPDIR"])/"mapped"
scratch.mkdir(exist_ok=True)
laser=os.environ["LASER"]
commands=[]


def run(*args, failure=False):
    assert not failure
    commands.append(" ".join(map(str,args)).replace(laser,"$LASER"))
    return subprocess.check_output(args,cwd=scratch,text=True)


sources=[flow.parent/"shared.lsrk",*(flow.parent/"shared"/(name+".lsrk")
         for name in ("columns","item_rows","mapped_sources","mapped_sources_test"))]
for source in sources:
    shutil.copyfile(source,scratch/source.name)
pin=os.environ.get("K_PIN") or os.environ["LASER_PIN"]
assert "git="+pin in run(laser,"--version")
unit="mapped_sources_test.lsrk"
report=checked(run,laser,unit)
assert report["passed"]==2 and not report["fuel_exhausted"]
result=dict(ok=True,compiler_pin=pin,commands=commands,passed_per_arm=report["passed"],
            sha256={p.name:hashlib.sha256(p.read_bytes()).hexdigest() for p in sources})
for target in ("native64","wasm32"):
    v=json.loads(run(laser,"verify",unit,"--target="+target,"--lean","--json"))
    assert v["ok"] and v["lean_certify_ok"] and not v["counterexamples"]
    n=v["lean_approved_sites"]
    result[target]=dict(approved=n,residual=v["lean_total_sites"]-n)
run(laser,"build",unit,"--target=wasm32","--lean","--release","-o","replay.wasm")
shutil.copyfile(flow.parent/"oracle/wasm.mjs",scratch/"wasm.mjs")
result["wasm"]=int(run("node","wasm.mjs"))
assert result["wasm"]==report["passed"]
(flow/"mapped.json").write_text(json.dumps(result,indent=2)+"\n")
print("Mapped source tests",report["passed"],"per arm and Wasm",flush=True)
