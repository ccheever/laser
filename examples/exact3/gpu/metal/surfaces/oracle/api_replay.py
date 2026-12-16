"""Public probe vectors can run in K without a Metal device."""
import json,os,shutil,subprocess
from pathlib import Path

def replay():
    work=Path(os.environ["TMPDIR"])/"api"
    work.mkdir(parents=True,exist_ok=True)
    for file in ["../shared.lsrk","../shared/gm_callbacks.lsrk","../native/native_host.lsrk","../native/native_present.lsrk","gm_surfaces.lsrk"]:
        shutil.copyfile(file,work/Path(file).name)
    helper=Path("oracle/replay.lsrk").read_text()
    cases=['from "shared.lsrk" import GmSurfaceConfig',
        'from "gm_surfaces.lsrk" import gm_surface_attach, gm_surfaces_unseen, gm_surfaces_holds, gm_surfaces_visible',
        helper[helper.index("fn gm_test_attach"):helper.index("// An effect trace")]]
    rows=Path("oracle/public.vectors").read_text().splitlines()
    for i in range(0,len(rows),10):
        cases+=[f"pub fn test_gm_public_{i}() -> bool:"]
        cases+=["\tif not ("+row+"): return false" for row in rows[i:i+10]]
        cases+=["\treturn true"]
    (work/"public.lsrk").write_text("\n".join(cases)+"\n")
    args=[os.environ["LASER"],"test","public.lsrk","--json"]
    result=json.loads(subprocess.check_output(args,cwd=work,text=True))
    assert result["ok"] and [e["status"] for e in result["entries"]]==["complete"]
    report=json.loads(Path("evidence.json").read_text())
    assert set(result["arms"])==set(report["rung2"]["arms"])
    report["commands"].append(dict(command="$LASER test public.lsrk --json",exit=0))
    report["rung2"]["vectors"]["public"]=len(rows)
    report["rung2"]["passed"]+=result["passed"]
    print("public API",len(rows),result["passed"],flush=True)
    Path("evidence.json").write_text(json.dumps(report,indent=2)+"\n")

if __name__=="__main__": replay()
