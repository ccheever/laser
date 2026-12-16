"""Exercise the lead's assembly without publishing into the lead directory."""
import os
import json
from pathlib import Path
import subprocess
import sys
import tempfile

from join_workspace import workspace

here=Path.cwd()
os.chdir("..")
sys.path.insert(0,str(Path.cwd()/"oracle"))
from combined import assemble

laser=os.environ["LASER"]
target=Path(os.environ["CARGO_TARGET_DIR"])
groups=json.loads(Path("joined.json").read_text())["groups"]
if "host_edits" not in groups:
    groups.insert(groups.index("editing")+1,"host_edits")
# A group that does not import host_edits can be left out while its own
# assembly conflict is open. The exclusion is recorded in the report.
excluded=[g for g in os.environ.get("JOIN_EXCLUDE","").split(",") if g]
groups=[g for g in groups if g not in excluded]
report=dict(groups=groups,excluded=excluded,compiler=os.environ["K_PIN"])
with tempfile.TemporaryDirectory(dir=target) as tmp:
    root,report["scratch_providers"]=workspace(here,tmp)
    os.chdir(root)
    dest=Path(tmp)/"build"
    dest.mkdir()
    assemble(groups,dest,report)
    del report["modules"]
    for arch in ("native64","wasm32"):
        build=[laser,"build","session.lsrk","--release","--lean","--target="+arch]
        if arch=="native64":
            build.extend(["--emit-abi",".","--static-lib","libsession.a"])
            output="libsession.a"
        else:
            build.extend(["-o","session.wasm"])
            output="session.wasm"
        p=subprocess.run(build,cwd=dest,capture_output=True,text=True)
        report[arch]=dict(command=" ".join(["$LASER"]+build[1:]),exit=p.returncode)
        if p.returncode:
            report[arch]["error"]=(p.stdout+p.stderr).replace(tmp,"$BUILD")[-2000:]
        else:
            report[arch]["bytes"]=(dest/output).stat().st_size
        print(arch,report[arch],flush=True)
        (here/"oracle/joined.json").write_text(json.dumps(report,indent=2)+"\n")
    os.chdir(here)
assert all(report[arch]["exit"]==0 for arch in ("native64","wasm32"))
