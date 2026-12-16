"""Check the exact mutation inputs. The ordinary check never resweeps a file."""
import csv
import hashlib
import inspect
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys

sys.path.insert(0,"oracle")
from check import build,evidence
from exchange import joined
from join import library
from overlay import replace
import mesh_sweep as sweep
import transport

folder=Path("mesh")
oracle=folder/"oracle"
receipt=folder/"sweep.json"


def digest(text):
    return hashlib.sha256(text.encode()).hexdigest()


def inputs(path):
    files=[Path("oracle/check.py"),Path("oracle/join.py"),Path("oracle/laser_tests.py")]
    files.extend(sorted(p for p in Path("vendor").rglob("*") if p.is_file()))
    if path.name=="access.lsrk":
        import check_mesh
        files.extend(oracle/f for f in ("features.lsrk","codec.lsrk","features.txt","codec.hex","tables.txt","replay.mjs"))
        code=library(extra=(oracle/"features.lsrk").read_text(),groups=("mesh",))
        driver=inspect.getsource(check_mesh.wasm)+inspect.getsource(check_mesh.instrument)
    else:
        files.extend([Path("oracle/group.mjs"),Path("oracle/contact_arenas.py"),oracle/"exchange.py"])
        if path==transport.production:
            files.extend(oracle/f for f in ("features.lsrk","features.txt","tables.txt","exchange/transfer.lsrk","transport.py","transfer.mjs"))
            code=transport.module()
            driver=inspect.getsource(run_sweep)
        else:
            from contacts import checks
            files.extend([oracle/"contacts.py",oracle/"exchange/storage.lsrk",
                          Path("geometry/oracle/replay.lsrk"),Path("terrain/oracle/replay.lsrk")])
            if path.stem!="directory":files.append(Path("geometry/oracle/vectors.txt"))
            if path.stem=="directory":files.extend([oracle/"headers.mjs",oracle/"tables.txt",oracle/"exchange/forest.lsrk"])
            if path.stem=="regions":files.append(oracle/"exchange/unranked.lsrk")
            code=joined(checks())
            driver=inspect.getsource(replace)
    if path!=transport.production:
        driver+="".join(inspect.getsource(f) for f in (sweep.test,sweep.directory_suite,sweep.prepare))
    manifest={str(p):hashlib.sha256(p.read_bytes()).hexdigest() for p in [path,*files]}
    return dict(source=digest(code),driver=digest(driver),files=digest(json.dumps(manifest,sort_keys=True)),
                compiler=evidence["compiler"],exact3=evidence["exact3"])


def run_sweep(path):
    # A private work directory per mutation also isolates each worker's Wasm.
    work=build/("audit-"+path.stem)
    work.mkdir(exist_ok=True)
    shutil.copyfile(path,work/path.name)
    env=dict(os.environ,P3_ROOT=str(Path.cwd()),PYTHONDONTWRITEBYTECODE="1")
    cmd='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; cd "$P3_ROOT" && '
    if path==transport.production:
        cmd+='python3 -B mesh/oracle/transport.py'
    else:
        cmd+='P3_BUILD="$KMUTATE_ROOT" python3 -B mesh/oracle/mesh_sweep.py test '+str(path)
    args=["kmutate",str(work/path.name),"--root",str(work),"--fast",cmd+" fast","--run",cmd,
          "--max","40","--jobs","2","--timeout","900","--out",str(build/(path.stem+".tsv"))]
    proc=subprocess.run(args,env=env)
    assert proc.returncode in (0,1)
    row=sweep.review(path)
    assert proc.returncode==int(row["equivalent"]>0)
    return row


def audit(update=False,record=False):
    report=json.loads(receipt.read_text())
    assert all(report[key]==evidence[key] for key in ("compiler","exact3"))
    for path in [*sweep.paths,transport.production]:
        row=report["files"].get(str(path))
        if record and path==transport.production:
            row=sweep.review(path)
            row["inputs"]=inputs(path)
            report["files"][str(path)]=row
        if row and row.get("inputs")==inputs(path):
            assert row["sha256"]==hashlib.sha256(path.read_bytes()).hexdigest()
            assert row["tried"]==row["refused"]+row["equivalent"]==len(row["results"])
            continue
        assert update,f"Changed mutation inputs for {path}. Run ./check.sh sweep"
        row=run_sweep(path)
        row["inputs"]=inputs(path)
        report["files"][str(path)]=row
    if update or record:receipt.write_text(json.dumps(report,indent=2)+"\n")
    evidence["audit_sha256"]=hashlib.sha256(receipt.read_bytes()).hexdigest()
    evidence["audit"]={name:{k:row[k] for k in ("tried","refused","equivalent")} for name,row in report["files"].items()}
    print("Verified mutation inputs",len(report["files"]),flush=True)


if __name__=="__main__":
    audit("update" in sys.argv,"record" in sys.argv)
