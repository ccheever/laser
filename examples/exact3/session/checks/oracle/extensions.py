"""Isolate each additive file and its tests for kmutate --fast."""
import csv
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory
from sweep import digest, source_for


def additions():
    return [f.stem for f in map(Path, Path("sources.order").read_text().splitlines())
            if f.name not in Path("oracle/sweeps/base.order").read_text().splitlines()]


def case(name):
    return Path("oracle/regressions",name+".lsrk")


def inputs(name):
    # Both operations only call the original graph. Keep other additions
    # and their tests out of this staging tree.
    files=json.loads(Path("oracle/sweeps/manifest.json").read_text())["files"]
    files={f:source_for(f) for f in files if not f.startswith("oracle/")}
    files["sources.order"]=Path("oracle/sweeps/base.order")
    files["stage.py"]=Path("oracle/sampling/stage.py")
    files["trial.py"]=Path("oracle/trial.py")
    files["oracle/wasm.js"]=Path("oracle/wasm.js")
    files[name+".lsrk"]=Path(name+".lsrk")
    files["tests.lsrk"]=case(name)
    return files


def identity(name):
    return dict(compiler=os.environ["K_PIN"],file=name,
                files={k:digest(p) for k,p in inputs(name).items()})


def result(name):
    return Path("oracle/sweeps",name+".tsv")


def counts(name):
    with result(name).open() as f:
        rows=list(csv.DictReader(f,delimiter="\t"))
    assert 0<len(rows)<=40
    assert all(r["file"]=="checks/"+name+".lsrk" and r["result"] in ("refused","SURVIVED") for r in rows)
    return dict(sample=len(rows),digest=digest(result(name)),
                survived=sum(r["result"]=="SURVIVED" for r in rows))


def validate(name):
    record=json.loads(result(name).with_suffix(".json").read_text())
    stats=counts(name)
    assert record==dict(inputs=identity(name),results=stats)
    with result(name).open() as f:
        escaped=[(r["line"],r["was"]+" to "+r["became"]) for r in csv.DictReader(f,delimiter="\t") if r["result"]=="SURVIVED"]
    with Path("mutation-survivors.tsv").open() as f:
        explained=[(r["line"],r["change"]) for r in csv.DictReader(f,delimiter="\t") if r["file"]==name+".lsrk" and r["reason"]]
    assert sorted(explained)==sorted(escaped),escaped
    return stats


def sweep(name):
    assert name in additions() and name.isidentifier()
    assert "git="+os.environ["K_PIN"] in subprocess.check_output([os.environ["LASER"],"--version"],text=True)
    before=identity(name)
    manifest=result(name).with_suffix(".json")
    if manifest.exists() and json.loads(manifest.read_text())["inputs"]==before:
        validate(name)
        return
    with TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as tmp:
        root=Path(tmp)/"session"
        for f,p in inputs(name).items():
            dest=root/"checks"/f
            dest.parent.mkdir(exist_ok=True,parents=True)
            shutil.copyfile(p,dest)
        cmd='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; cd checks && python3 -B trial.py '+name
        out=Path(tmp)/"results.tsv"
        p=subprocess.run(["kmutate","checks/"+name+".lsrk","--root",".","--fast",cmd+" fast","--run",cmd+" full","--max","12","--jobs","1","--seed","1","--out",out],cwd=root)
        assert p.returncode in (0,1) and identity(name)==before
        shutil.copyfile(out,result(name))
    stats=counts(name)
    assert stats["sample"]==12
    manifest.write_text(json.dumps(dict(inputs=before,results=stats),indent=2)+"\n")


if __name__=="__main__":
    sweep(sys.argv[1])
