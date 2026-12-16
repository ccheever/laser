"""Refresh only the selected sources. Retain provenance for prior samples."""
import csv
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
from fingerprint import MANIFEST,SAMPLES,inputs,records,validate

os.environ["SES_DRIVER_TYPES"]=str(Path("../types.lsrk").resolve())
target=Path(os.environ["CARGO_TARGET_DIR"])
os.environ["TMPDIR"]=str(target.resolve())
version=subprocess.check_output([os.environ["LASER"],"--version"],text=True)
pin=re.search(r"git=(\w+)",version)[1]
names=Path("sources.order").read_text().split()
selected=set(sys.argv[1:] or names)
assert selected and selected.issubset(names)
old=records()
manifest=json.loads(MANIFEST.read_text()) if MANIFEST.exists() else {}
with tempfile.TemporaryDirectory(dir=target) as scratch:
    rows=[]
    for f in names:
        if f not in selected:
            rows.extend(r for r in old if r["file"]==f)
            continue
        out=Path(scratch)/(f+".tsv")
        cmd=["kmutate",f,"--root",".","--max","4","--seed","5","--jobs","1","--run","./check.sh replay","--out",str(out)]
        print(" ".join(cmd),flush=True)
        p=subprocess.run(cmd)
        if p.returncode not in (0,1) or not out.exists():
            raise RuntimeError(f)
        with out.open() as stream:
            reader=csv.DictReader(stream,delimiter="\t")
            group=list(reader)
            assert group and all(r["result"] in ("refused","SURVIVED") for r in group)
            rows.extend(group)
            manifest[f]=inputs(f,pin,group)
    with SAMPLES.open("w") as stream:
        writer=csv.DictWriter(stream,fieldnames=reader.fieldnames,delimiter="\t",lineterminator="\n")
        writer.writeheader()
        writer.writerows(rows)
    MANIFEST.write_text(json.dumps(manifest,sort_keys=True,indent=2)+"\n")
    print("Refused",sum(r["result"]=="refused" for r in rows),"of",len(rows))
    validate()
