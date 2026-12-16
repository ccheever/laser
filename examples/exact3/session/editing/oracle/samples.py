"""Bind a kmutate run to both its unchanged scratch copy and the live inputs."""
import csv
import hashlib
import json
import os
from pathlib import Path
import shutil
import sys


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def inputs(base):
    files=set(x for x in (base/"sources.order").read_text().splitlines() if x)
    files.update(("sources.order","../types.lsrk","../oracle/replay_result.py"))
    for name in ("sample.py","stage.py","style_support.py","subset.py","render.py","replay.lsrk","restore.lsrk","vectors.jsonl"):
        files.add("oracle/"+name)
    for name in ("vendor","../shared"):
        files.update(str(p.relative_to(base)) for p in (base/name).rglob("*.lsrk"))
    return dict(compiler_pin=os.environ["K_PIN"],files={name:digest(base/name) for name in sorted(files)})


def read(path,subject):
    with path.open() as stream:
        rows=list(csv.DictReader(stream,delimiter="\t"))
    assert 0<len(rows)<=40
    source=Path(subject+".lsrk").read_text().splitlines()
    for row in rows:
        assert row["file"]=="editing/"+subject+".lsrk"
        assert source[int(row["line"])-1].strip()==row["source"].strip()
        assert row["result"] in ("refused","SURVIVED")
    return dict(sha256=digest(path),total=len(rows),
                survivors=[[r["line"],r["was"],r["became"]] for r in rows if r["result"]=="SURVIVED"])


def results(subject):
    return Path("oracle",subject+"-mutations.tsv")


record=Path("oracle/samples.json")


def verify():
    if not record.exists():
        return {}
    saved=json.loads(record.read_text())
    assert inputs(Path("."))==saved["inputs"],"Stale editing mutation inputs"
    with Path("mutation-survivors.tsv").open() as stream:
        reasons=list(csv.DictReader(stream,delimiter="\t"))
    for name,result in saved["samples"].items():
        assert read(results(name),name)==result,name
        for line,old,new in result["survivors"]:
            assert any(row["file"]==name+".lsrk" and row["line"]==line
                       and row["change"]==old+" to "+new and row["reason"].strip()
                       for row in reasons),(name,line,old,new)
    print("Verified editing mutation samples",sorted(saved["samples"]),flush=True)
    return dict(sha256=digest(record),subjects=sorted(saved["samples"]))


if __name__=="__main__":
    if len(sys.argv)>1:
        key=inputs(Path("."))
        samples={}
        if record.exists():
            old=json.loads(record.read_text())
            if old["inputs"]==key:
                samples=old["samples"]
        for name in sys.argv[1:]:
            run=Path(os.environ["TMPDIR"])/("edmut-"+name)
            root=Path(run.with_suffix(".dir").read_text().strip())/"editing"
            assert inputs(root)==key,name
            src=run.with_suffix(".tsv")
            samples[name]=read(src,name)
            shutil.copyfile(src,results(name))
        record.write_text(json.dumps(dict(inputs=key,samples=samples),indent=2)+"\n")
    verify()
