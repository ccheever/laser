"""One source graph for regular builds and isolated mutation copies."""
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
from render import replay


def stage(dest, report=None):
    imports=[]
    shutil.copyfile(Path(os.environ.get("SES_TYPES","../types.lsrk")),dest/"types.lsrk")
    shared=Path(os.environ.get("SES_SHARED","../shared"))
    bodies=[]
    for f in Path("sources.order").read_text().splitlines():
        if f.startswith("vendor/"): continue
        for line in Path(f).read_text().splitlines():
            if line.startswith('from "../shared/'):
                name=Path(line.split('"')[1]).name
                shutil.copyfile(shared/name,dest/name)
                line=line.replace("../shared/","")
            (imports if line.startswith("from ") else bodies).append(line)
    for f in Path("vendor/base").glob("*.lsrk"):
        if report is not None:
            snapshot=sorted(Path("../../base/snapshot").glob("[0-9][0-9][0-9]"))[-1]
            assert f.read_bytes()==(snapshot/f.name).read_bytes()
            report.setdefault("base",{})[f.name]=snapshot.name
            print(f.name,"matches base",snapshot.name,flush=True)
        shutil.copyfile(f,dest/f.name)
    return "\n".join(imports+bodies)+"\n"


def focused(tests, file):
    # Keep private helpers and run only the selected module's vectors.
    def keep(match):
        name=match["name"]
        if name.startswith("absolute"):
            owner="absolute"
        elif name.startswith(("line_", "error_", "lifecycle", "stale", "storage", "owner",
                              "invalid_records", "malformed_store", "answer_kinds", "pages", "publish")):
            owner="client"
        else:
            owner="directories"
        return match[0] if file==owner or name=="request_fields" and file=="client" else ""
    return re.sub(r"^pub fn test_ses_transport_(?P<name>\w+)\(\) -> bool:\n(?:\t[^\n]*\n)+",
                  keep,tests,flags=re.M)


def wasm(run,laser,dest,source):
    entry=dest/"fault.lsrk"
    output=dest/"fault.wasm"
    entry.write_text(source)
    run(laser,"build",entry,"--target=wasm32","-o",output)
    p=run("node","oracle/wasm.js",output,check=False)
    if p.returncode:
        if "Error: laser_test_ses_" not in p.stderr:
            raise RuntimeError(p.stderr[-1000:])
        return False
    assert int(p.stdout)==source.count("pub fn test_")>0
    return True


def check(dest,mode):
    laser=os.environ["LASER"]
    source=stage(dest)
    tests=replay()
    def run(*cmd,check=True):
        p=subprocess.run(cmd,text=True,capture_output=True)
        if check and p.returncode:
            print((p.stdout+p.stderr)[-1400:],file=sys.stderr)
            p.check_returncode()
        return p
    if mode=="fast":
        return wasm(run,laser,dest,source+focused(tests,os.environ["SES_FILE"]))
    suite=dest/"suite.lsrk"
    suite.write_text(source+tests)
    stats=json.loads(run(laser,"test",suite,"--json").stdout)
    return (stats["ok"] and stats["passed"]==tests.count("pub fn test_")
            and [e["status"] for e in stats["entries"]]==["complete"]
            and set(stats["arms"])=={"native-o3","native-asan-ubsan","pilot"})


if __name__=="__main__":
    with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as td:
        raise SystemExit(0 if check(Path(td),sys.argv[1]) else 1)
