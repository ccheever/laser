"""Check each sweep against its inputs. Keep the original five receipts intact."""
from hashlib import sha256
import json
import os
from pathlib import Path
import subprocess
import sys

root = Path(__file__).resolve().parents[2]
folder = root/"window"
oracle = folder/"oracle"
initial = oracle/"mutations.json"
manifest = oracle/"sweeps.json"

def digest(data):
    return sha256(data).hexdigest()

def snapshot():
    files = [
        folder/"join.txt", folder/"check.sh", oracle/"replay.lsrk",
        oracle/"vectors.txt", oracle/"sweep.py", oracle/"quick.py",
        root/"types.lsrk", root/"shared/oracle/labels.py",
        root/"vendor/model/tags.lsrk", root/"vendor/scene/bytes.lsrk",
        root/"vendor/location/store.lsrk", root/"vendor/location/study.lsrk",
        *sorted((root/"oracle").glob("*.py")),root/"oracle/group.js",root/"oracle/group.lsrk",
    ]
    for name in (folder/"join.txt").read_text().splitlines():
        path=(folder/name).resolve()
        files.append(path)
        if path.name.endswith("_api.lsrk"):
            files.append(path.with_name(path.name.replace("_api","")))
    return {str(p.relative_to(root)):digest(p.read_bytes()) for p in files}

def records():
    graph=snapshot()
    original=json.loads(initial.read_text())
    dependencies=dict(graph)
    # The lifetime cases are appended after the complete original test file.
    # The old five kernels never call the new kernel.
    dependencies.pop("window/lifetime.lsrk")
    dependencies.pop("window/oracle/quick.py")
    dependencies["window/join.txt"]=digest((folder/"join.txt").read_bytes().removesuffix(b"lifetime.lsrk\n"))
    dependencies["window/oracle/replay.lsrk"]=digest((oracle/"replay.lsrk").read_bytes().split(b"\n// Window resource tests\n")[0])
    rows={}
    for source in sorted(folder.glob("*.lsrk")):
        name=source.stem
        files=graph if name=="lifetime" else dependencies
        report=oracle/(name+".tsv")
        rows[name]=dict(inputs=digest(json.dumps(files,sort_keys=True).encode()),
                        report=digest(report.read_bytes()) if report.exists() else None)
    return dict(compiler=os.environ["K_PIN"],sha256=graph,results=rows,
                prior_sha256=digest(initial.read_bytes()), prior_compiler=original["compiler"]),dependencies

def main():
    version=subprocess.check_output([os.environ["LASER"],"--version"],text=True).strip()
    if f'git={os.environ["K_PIN"]}' not in version.split():
        raise SystemExit("compiler pin mismatch: "+version)
    now,baseline=records()
    old=json.loads(manifest.read_text())
    if sys.argv[1:]==["refresh"]:
        changed=[k for k,row in now["results"].items() if row!=old["results"].get(k)]
        if changed:
            subprocess.run([sys.executable,oracle/"sweep.py",*changed],cwd=root,check=True)
            now,_=records()
            manifest.write_text(json.dumps(now,indent=2,sort_keys=True)+"\n")
        return
    if old!=now:
        raise SystemExit("mutation inputs changed. Check the pin and run ./check.sh audit")

if __name__=="__main__":
    main()
