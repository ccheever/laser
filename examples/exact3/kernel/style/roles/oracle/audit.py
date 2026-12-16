"""Validate the recorded kmutate run. Replay every new survivor probe."""
import csv, hashlib, json, os, runpy, subprocess
from pathlib import Path

here=Path("roles/oracle")
sweep=runpy.run_path(str(here/"sweep.py"))
record=here/"sweep.json"
raw=here/"sweeps.tsv"
command="python3 -B roles/oracle/sweep.py"

def collect():
    src=Path(os.environ["CARGO_TARGET_DIR"])/"sweep"
    stamp=sweep["identity"]()
    with raw.open("w") as output:
        for i,name in enumerate(sweep["files"]):
            assert json.loads((src/(name+".json")).read_text())==stamp,name
            header,*rows=(src/(name+".tsv")).read_text().splitlines()
            if i==0: print(header,file=output)
            assert rows and all(row.split("\t")[0]==name for row in rows)
            for row in rows: print(row,file=output)
    record.write_text(json.dumps(dict(command=command,inputs=stamp,
          sha256=hashlib.sha256(raw.read_bytes()).hexdigest()),indent=2)+"\n")

def audit(c,body):
    if not record.exists() or json.loads(record.read_text())["inputs"]!=sweep["identity"]():
        subprocess.run(["python3","-B",here/"sweep.py"],check=True)
        collect()
    data=json.loads(record.read_text())
    assert data["sha256"]==hashlib.sha256(raw.read_bytes()).hexdigest()
    rows=list(csv.DictReader(raw.read_text().splitlines(),delimiter="\t"))
    explanations=list(csv.DictReader(Path("roles/mutation-survivors.tsv").read_text().splitlines(),delimiter="\t"))
    counts={}
    used=set()
    extra=(here/"extra/boundaries.lsrk").read_text()
    occurrences={}
    for name in sweep["files"]:
        samples=[r for r in rows if r["file"]==name]
        assert 0<len(samples)<=40
        stats=counts[name]=dict(seeded=len(samples),refused=0,equivalent=0,additional=0)
        for r in samples:
            if r["result"]=="refused":
                stats["refused"]+=1
                continue
            assert r["result"]=="SURVIVED",r
            reason=next((a for a in explanations if all(a[k]==r[k] for k in ("file","line","was","became"))),None)
            if reason:
                assert reason["reason"]
                used.add(explanations.index(reason))
                stats["equivalent"]+=1
                continue
            line=(here.parent/name).read_text().splitlines()[int(r["line"])-1]
            assert line.strip()==r["source"] and body.count(line)==1,r
            key=(name,r["line"],r["was"],r["became"])
            at=occurrences.get(key,0)
            pos=line.index(r["was"],at)
            occurrences[key]=pos+len(r["was"])
            changed=line[:pos]+line[pos:].replace(r["was"],r["became"],1)
            src=c.work/"survivor.lsrk"
            src.write_text(body.replace(line,changed)+"\n"+extra)
            negative=json.loads(c.run(c.laser,"test",src,"--json",rejected=True))
            assert negative["failed"] and negative["arms"]==c.arms
            stats["additional"]+=1
    assert len(used)==len(explanations)
    print("kmutate",counts,flush=True)
    return dict(command=command,counts=counts,sha256=data["sha256"])

if __name__=="__main__": collect()
