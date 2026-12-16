"""Use the lead's group renderers in a private workspace with host_edits added."""
from pathlib import Path
import hashlib
import json
import os
import shutil
import subprocess
import sys
import tempfile

from join_workspace import workspace

here=Path.cwd()
report=json.loads(Path("oracle/joined.json").read_text())
assert report["compiler"]==os.environ["K_PIN"]
laser=os.environ["LASER"]
with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as tmp:
    root,changes=workspace(here,tmp)
    assert report["scratch_providers"]==changes
    sys.path.insert(0,str(root/"oracle"))
    from suite import cases,complete,assemble,replay_source
    os.chdir(root)
    dest=Path(tmp)/"build"
    dest.mkdir()
    check={}
    assemble(report["groups"],dest,check)
    assert all(check[key]==report[key] for key in ("sha256","inputs"))
    suite=dest/"suite.lsrk"
    counts={}
    with suite.open("w") as f:
        f.write(replay_source(dest))
        for group in report["groups"]:
            tests=cases(group)
            counts[group]=tests.count("pub fn test_")
            f.write("\n"+tests+"\n")
    print(counts,flush=True)
    commands=[]
    def run(*cmd):
        commands.append(" ".join(cmd).replace(laser,"$LASER"))
        return subprocess.check_output(cmd,cwd=dest,text=True,env={**os.environ,"TMPDIR":tmp})
    result=complete(json.loads(run(laser,"test",suite.name,"--native-timeout-ms","3600000","--pilot-fuel","300000000","--json")),suite.name)
    assert result["ok"] and not result["fuel_exhausted"]
    assert set(result["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    print(result["passed"],result["arms"],flush=True)
    image=suite
    shutil.copyfile("checks/oracle/wasm.js",dest/"wasm.js")
    run(laser,"build",image.name,"--lean","--release","--target=wasm32",
        "--wasm-ld-arg","-zstack-size=1048576","-o","suite.wasm")
    wasm=int(run("node","wasm.js","suite.wasm"))
    assert wasm==result["passed"]==sum(counts.values())
    print(wasm,"wasm32",flush=True)
    report["replay"]=dict(commands=commands,counts=counts,passed=result["passed"],
        arms=result["arms"],wasm=wasm,wasm_sha256=hashlib.sha256(image.read_bytes()).hexdigest(),sha256=hashlib.sha256(suite.read_bytes()).hexdigest())
    (here/"oracle/joined.json").write_text(json.dumps(report,indent=2)+"\n")
    os.chdir(here)
