"""Use the lead's group renderers in a private workspace with host_edits added."""
from pathlib import Path
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile

here=Path.cwd()
report=json.loads(Path("oracle/joined.json").read_text())
assert report["compiler"]==os.environ["K_PIN"]
laser=os.environ["LASER"]
with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as tmp:
    root=Path(tmp)/"session"
    shutil.copytree(here.parent,root,symlinks=True)
    for other in here.parent.parent.iterdir():
        if other.is_dir() and other!=here.parent:
            (Path(tmp)/other.name).symlink_to(other,target_is_directory=True)
    sys.path.insert(0,str(root/"oracle"))
    from suite import cases,complete,assemble
    from render import replay
    host_cases=replay()
    os.chdir(root)
    dest=Path(tmp)/"build"
    dest.mkdir()
    check={}
    assemble(report["groups"],dest,check)
    assert all(check[key]==report[key] for key in ("sha256","inputs"))
    suite=dest/"suite.lsrk"
    counts={}
    with suite.open("w") as f:
        f.write((dest/"session.lsrk").read_text())
        for group in report["groups"]:
            tests=host_cases if group=="host_edits" else cases(group)
            counts[group]=tests.count("pub fn test_")
            f.write("\n"+tests+"\n")
    print(counts,flush=True)
    commands=[]
    def run(*cmd):
        commands.append(" ".join(cmd).replace(laser,"$LASER"))
        return subprocess.check_output(cmd,cwd=dest,text=True,env={**os.environ,"TMPDIR":tmp})
    result=complete(json.loads(run(laser,"test",suite.name,"--pilot-fuel","300000000","--json")),suite.name)
    assert result["ok"] and not result["fuel_exhausted"]
    assert set(result["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    print(result["passed"],result["arms"],flush=True)
    # Archive's large tests need a custom stack. Keep its arena loans
    # in one module in the wasm test image only (archive/NOTES.md).
    source=suite.read_text()
    pages=(dest/"abandoned.lsrk").read_text().split("\n",1)[1]
    pages=pages.replace("pub fn ses_pages_","fn ses_pages_")
    source,n=re.subn('^from "abandoned.lsrk" import .*\n',"",source,flags=re.M)
    assert n==1 and re.search('^from "types.lsrk" import .*SesAbandoned',source,re.M)
    at=re.match(r'(?:from .*\n)+',source).end()
    image=dest/"wasm_suite.lsrk"
    image.write_text(source[:at]+pages+"\n"+source[at:])
    runner=Path("archive/oracle/wasm.js").read_text().replace("laser_test_ses_archive_","laser_test_ses_")
    (dest/"wasm.js").write_text(runner)
    run(laser,"build",image.name,"--lean","--release","--target=wasm32",
        "--wasm-ld-arg","-zstack-size=1048576","-o","suite.wasm")
    wasm=int(run("node","wasm.js","suite.wasm"))
    assert wasm==result["passed"]==sum(counts.values())
    print(wasm,"wasm32",flush=True)
    report["replay"]=dict(commands=commands,counts=counts,passed=result["passed"],
        arms=result["arms"],wasm=wasm,wasm_sha256=hashlib.sha256(image.read_bytes()).hexdigest(),sha256=hashlib.sha256(suite.read_bytes()).hexdigest())
    (here/"oracle/joined.json").write_text(json.dumps(report,indent=2)+"\n")
    os.chdir(here)
