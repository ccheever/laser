"""A fast replay gate plus the slower per-site campaign."""
import csv
import json
import os
from pathlib import Path
import subprocess as sp

# Disjoint observable errors are injected together. Require a failing
# comparison for each affected entry on the same committed inputs.
SEEDS=[
    ("span.bytes>=WEB_HOIST_THRESHOLD_BYTES", "span.bytes>WEB_HOIST_THRESHOLD_BYTES", "ratio_1"),
    ("limit>denom:", "limit>=denom:", "ratio_"),
    ("if b==43: b=45","if b==43: b=44","url_"),
    ("b==42 or b==59","b==41 or b==59","connect_"),
    ("value<=65535","value<65535","v2_"),
    ("b\"; worker-src 'none'\"","b\"; worker-src 'self'\"","base_"),
    ('b"importmap"','b"importmax"',"scan_"),
    ('b"An element is not closed"','b"An element is open"',"docs_"),
    ("prev==4: name.live=1","prev==4: name.live=0","session_"),
    ('b"get "','b"set "',"close_"),
    ("if prev==46: continue","if prev==47: continue","helpers_"),
]

def refuse(d,laser):
    src=(d/"replay.lsrk").read_text()
    for before,after,_ in SEEDS:
        assert before in src, before
        src=src.replace(before,after,1)
    f=d/"seeded.lsrk"
    f.write_text(src)
    p=sp.run([laser,"test",f,"--json"],stdout=sp.PIPE,text=True)
    data=json.loads(p.stdout)
    assert p.returncode and not data["ok"] and not data["fuel_exhausted"]
    names=[f["test"] for f in data["failures"]]
    for _,_,prefix in SEEDS:
        assert any(n.startswith("test_web_chunks_"+prefix) for n in names),prefix
    return dict(command="laser test seeded.lsrk --json",changed=len(SEEDS),failed_checks=data["failed"])

def campaign(work):
    env=dict(os.environ,WEB_TYPES=str(Path("../types.lsrk").resolve()))
    counts={}
    for file in sorted(Path(".").glob("chunk_*.lsrk")):
        command="./check.sh js-replay" if file.stem in ("chunk_closure","chunk_js") else "./check.sh replay"
        if env.get("LANE_ROOT"):
            command='. "$LANE_ROOT/lane-env.sh" && '+command
        path=work/(file.stem+".tsv")
        limit=80 if file.stem=="chunk_api" else 40
        sp.run(["kmutate",file,"--root",".","--max",str(limit),"--run",command,"--out",path],env=env,check=True)
        rows=list(csv.DictReader(path.open(),delimiter="\t"))
        assert rows
        counts[file.name]=dict(seeded=len(rows),refused=sum(row["result"]=="refused" for row in rows))
        for row in rows:
            if row["result"]=="refused": continue
            key=f"{row['file']}\t{row['line']}\t{row['was']} to {row['became']}\t"
            if row["result"]!="SURVIVED" or key not in Path("mutation-survivors.tsv").read_text():
                raise SystemExit(str(row))
    return dict(command="./check.sh mutate",files=counts)
