"""Verify recorded inputs first and resample only a changed file."""
from pathlib import Path
import csv,hashlib,json,os,subprocess
from extra import additions

def signature(row):
    return tuple(row[k] for k in ("file","line","was","became"))

def sweep(work,version):
    summary={}
    cache=Path("mutations.json")
    entries=json.loads(cache.read_text()) if cache.exists() else {}
    with Path("mutation-survivors.tsv").open() as f:
        reasons={signature(r):r["reason"] for r in csv.DictReader(f,delimiter="\t")}
    earlier=json.loads(Path("survey-inputs.json").read_text())
    original=earlier["inputs"]
    # The older inputs remain pinned even after changing the orchestrator.
    # New suites are appended and leave the original K cases unmodified.
    paths=Path("order").read_text().splitlines()
    from fast import inputs
    for path in paths:
        if path.startswith("vendor/"):continue
        item=entries.get(path,{})
        name=path[:-5]
        if path in original and item.get("hash")==earlier["hash"]:
            keep=[p for p in original if p.endswith((".lsrk",".jsonl",".js")) or p=="oracle/cases.py"]
            unchanged=all(hashlib.sha256(Path(p).read_bytes()).hexdigest()==original[p] for p in keep)
            if unchanged:
                summary[path]=item
                continue
        if name not in additions():
            raise RuntimeError("changed historical input needs a scoped fixture: "+path)
        files=[*inputs(name),Path("../types.lsrk"),Path("oracle/fast.py"),Path("oracle/extra.py"),Path("oracle/mutations.py"),
               Path("oracle/wasm.js"),Path("oracle/cases.py"),Path("oracle/"+name+"_tests.lsrk")]
        if name in ("lines","launch_rows"):files.append(Path("oracle/launch-fixed.jsonl"))
        hashes={str(p):hashlib.sha256(p.read_bytes()).hexdigest() for p in files}
        key=hashlib.sha256(json.dumps([version,hashes]).encode()).hexdigest()
        if item.get("hash")==key:
            summary[path]=item
            continue
        output=work/(path+".tsv")
        output.unlink(missing_ok=True)
        command="python3 -B oracle/fast.py "+name
        cmd=["kmutate",path,"--root",".","--jobs","2","--max","12","--seed","19",
             "--fast",command+" fast","--run",command+" native"]
        env=dict(os.environ,MEASURE_TYPES=str(Path("../types.lsrk").resolve()))
        status=subprocess.run([*cmd,"--out",str(output)],env=env).returncode
        if status not in (0,1): raise RuntimeError(path)
        with output.open() as f:rows=list(csv.DictReader(f,delimiter="\t"))
        assert len(rows)==12
        for r in rows:r.pop("seconds",None)
        summary[path]=dict(hash=key,compiler=version,inputs=hashes,command=cmd,sample=len(rows),rows=rows)
        entries[path]=summary[path]
        cache.write_text(json.dumps(entries,indent=2)+"\n")
    unknown=[]
    for path,job in summary.items():
        assert len(job["rows"])==job["sample"]==12
        for row in job["rows"]:
            if row["result"]=="refused":continue
            if row["result"]=="SURVIVED" and reasons.get(signature(row)):continue
            unknown.append(row)
    if unknown:raise RuntimeError("unexplained mutations: "+str(unknown))
    return summary
