"""Each fault first runs the committed answers in the Wasm build."""
from pathlib import Path
import csv, hashlib, json, os, subprocess

def signature(row):
    return tuple(row[k] for k in ("file","line","was","became"))

def sweep(work,version):
    summary={}
    cache=work/"mutations.json"
    entries=json.loads(cache.read_text()) if cache.exists() else {}
    with Path("mutation-survivors.tsv").open() as f:
        reasons={signature(r):r["reason"] for r in csv.DictReader(f,delimiter="\t")}
    digest=hashlib.sha256(version.encode())
    for path in ["order","check.sh","oracle/check.py","oracle/cases.py","oracle/private.lsrk",
                 "oracle/mutations.py","oracle/wasm.js","oracle/vectors.jsonl","../types.lsrk",
                 *Path("order").read_text().splitlines(),*sorted(Path("vendor").rglob("*.lsrk"))]:
        digest.update(Path(path).read_bytes())
    key=digest.hexdigest()
    for path in Path("order").read_text().splitlines():
        if path.startswith("vendor/"): continue
        if entries.get(path,{}).get("hash")==key:
            summary[path]=entries[path]
            continue
        output=work/(path+".tsv")
        output.unlink(missing_ok=True)
        cmd=["kmutate",path,"--root",".","--jobs","2","--max","12","--seed","19",
             "--run","./check.sh mutant"]
        env=dict(os.environ,MEASURE_TYPES=str(Path("../types.lsrk").resolve()))
        status=subprocess.run([*cmd,"--out",str(output)],env=env).returncode
        if status not in (0,1): raise RuntimeError(path)
        with output.open() as f: rows=list(csv.DictReader(f,delimiter="\t"))
        assert len(rows)==12
        for r in rows: r.pop("seconds",None)
        summary[path]=dict(hash=key,command=cmd,sample=len(rows),rows=rows)
        cache.write_text(json.dumps(summary,indent=2)+"\n")
    unknown=[]
    for path,job in summary.items():
        assert len(job["rows"])==job["sample"]==12
        for row in job["rows"]:
            if row["result"]=="refused": continue
            if row["result"]=="SURVIVED" and reasons.get(signature(row)): continue
            unknown.append(row)
    if unknown: raise RuntimeError("unexplained mutations: "+str(unknown))
    Path("mutations.json").write_text(json.dumps(summary,indent=2)+"\n")
    return summary
