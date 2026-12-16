"""Run kmutate on the implementation files with an isolated frozen replay."""
import csv
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def source_for(path):
    # Logical paths in the isolated kmutate root. The standalone tools
    # run there directly, without joined staging or evidence lookup.
    path=Path(path)
    if path in (Path("oracle/mutate.py"),Path("oracle/stage.py")):
        return Path("oracle/sampling",path.name)
    return path


def inputs():
    files=[Path("sources.order"), Path("../types.lsrk"), Path("debug.lsrk")]
    files.extend(Path(f) for f in Path("sources.order").read_text().splitlines())
    files.extend(Path("vendor").rglob("*.lsrk"))
    files.extend(Path("oracle").glob("*.lsrk"))
    files.extend(Path("oracle",n) for n in ("mutate.py","render.py","stage.py","vectors.jsonl","wasm.js"))
    for f in ("ask_count","body_error","body_view","door","fault_errors","hits"):
        files.append(Path("../shared",f+".lsrk"))
    return {str(f):digest(source_for(f)) for f in sorted(files)}


def sweep():
    os.environ["TMPDIR"]=os.environ["CARGO_TARGET_DIR"]
    pin=os.environ["K_PIN"]
    assert "git="+pin in subprocess.check_output([os.environ["LASER"],"--version"],text=True)
    manifest={"compiler":pin,"files":inputs(),"results":{}}
    dest=Path("oracle/sweeps")
    dest.mkdir(exist_ok=True)
    # The lead requests reruns for edited implementation files only.
    # Retain the exact earlier input manifest beside its raw results.
    prior=dest/"initial/manifest.json"
    previous=json.loads(prior.read_text())
    manifest["initial_sha256"]=digest(prior)
    manifest["retained"]=[]
    with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as d:
        root=Path(d)/"session"
        for name in manifest["files"]:
            target=root/"checks"/name
            target.parent.mkdir(parents=True,exist_ok=True)
            shutil.copyfile(source_for(name),target)
        command='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; cd checks && python3 -B oracle/mutate.py'
        for name in ["debug.lsrk",*Path("sources.order").read_text().splitlines()]:
            count=12 if name=="payload.lsrk" else 8 if name in ("projection.lsrk","delivery.lsrk","outputs.lsrk") else 4
            out=dest/(Path(name).stem+".tsv")
            if previous["files"].get(name)==manifest["files"][name]:
                stats=previous["results"][name]
                assert digest(out)==stats["digest"] and previous["compiler"]==pin
                manifest["retained"].append(name)
                manifest["results"][name]=stats
                continue
            args=["kmutate","checks/"+name,"--root",".","--run",command,
                  "--max",str(count),"--jobs","1","--seed","1","--out",str(out.resolve())]
            print("Sampling",name,flush=True)
            p=subprocess.run(args,cwd=root)
            if not out.is_file() or p.returncode not in (0,1):
                raise RuntimeError(name)
            rows=list(csv.DictReader(out.open(),delimiter="\t"))
            assert len(rows)==count and all(r["result"] in ("refused","SURVIVED") for r in rows)
            manifest["results"][name]={"sample":count,"digest":digest(out),
                "survived":sum(r["result"]=="SURVIVED" for r in rows)}
    assert manifest["files"]==inputs()
    (dest/"manifest.json").write_text(json.dumps(manifest,indent=2)+"\n")


def verify():
    root=Path("oracle/sweeps")
    manifest=json.loads((root/"manifest.json").read_text())
    assert manifest["compiler"]==os.environ["K_PIN"] and manifest["files"]==inputs()
    assert set(manifest["results"])=={"debug.lsrk",*Path("sources.order").read_text().splitlines()}
    prior=root/"initial/manifest.json"
    assert digest(prior)==manifest["initial_sha256"]
    previous=json.loads(prior.read_text())
    assert previous["compiler"]==manifest["compiler"]
    for name in manifest["retained"]:
        assert previous["files"][name]==manifest["files"][name]
        assert previous["results"][name]==manifest["results"][name]
    from regression import MISSED
    survivors=[]
    for f,stats in manifest["results"].items():
        path=root/(Path(f).stem+".tsv")
        assert stats["digest"]==digest(path)
        with path.open() as file:
            rows=list(csv.DictReader(file,delimiter="\t"))
        assert len(rows)==stats["sample"]>0
        assert all(r["file"]=="checks/"+f and r["result"] in ("refused","SURVIVED") for r in rows)
        escaped=[r for r in rows if r["result"]=="SURVIVED"]
        assert len(escaped)==stats["survived"]
        survivors.extend((f,r["line"],r["was"]+" to "+r["became"]) for r in escaped)
    with Path("mutation-survivors.tsv").open() as file:
        explained=[(r["file"],r["line"],r["change"]) for r in csv.DictReader(file,delimiter="\t") if r["reason"]]
    fixed=[("delivery.lsrk","18",old+" to "+new) for old,new in MISSED]
    assert sorted(survivors)==sorted(explained+[key for key in fixed if key in survivors]),survivors
    return manifest["results"]


if __name__=="__main__":
    sweep()
