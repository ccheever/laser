"""Refresh changed sources with a focused Wasm gate and full replay fallback."""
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
target=Path(os.environ["CARGO_TARGET_DIR"]).resolve()
target.mkdir(exist_ok=True,parents=True)
os.environ["TMPDIR"]=str(target)
version=subprocess.check_output([os.environ["LASER"],"--version"],text=True)
pin=re.search(r"git=(\w+)",version)[1]
names=Path("sources.order").read_text().split()
selected=set(sys.argv[1:] or names)
assert selected and selected.issubset(names)
rows=records()
manifest=json.loads(MANIFEST.read_text()) if MANIFEST.exists() else {}
with tempfile.TemporaryDirectory(dir=target) as scratch:
    for f in names:
        if f not in selected:continue
        old=[r for r in rows if r["file"]==f]
        item=manifest.get(f,{})
        if old and item==inputs(f,item["compiler"],old):
            print("Unchanged",f,flush=True)
            continue
        out=Path(scratch)/(f+".tsv")
        cmd=["kmutate",f,"--root",".","--max","40","--seed","5","--jobs","2",
             "--fast","./check.sh fast "+f,"--run","./check.sh replay "+f,"--out",str(out)]
        print(" ".join(cmd),flush=True)
        p=subprocess.run(cmd)
        if p.returncode not in (0,1) or not out.exists():raise RuntimeError(f)
        with out.open() as stream:
            reader=csv.DictReader(stream,delimiter="\t")
            group=list(reader)
            assert group and all(r["result"] in ("refused","SURVIVED") for r in group),group
        rows=[r for r in rows if r["file"]!=f]+group
        rows.sort(key=lambda r:names.index(r["file"]))
        manifest[f]=inputs(f,pin,group)
        with SAMPLES.open("w") as stream:
            writer=csv.DictWriter(stream,fieldnames=reader.fieldnames,delimiter="\t",lineterminator="\n")
            writer.writeheader()
            writer.writerows(rows)
        MANIFEST.write_text(json.dumps(manifest,sort_keys=True,indent=2)+"\n")
    print("Refused",sum(r["result"]=="refused" for r in rows),"of",len(rows))
    validate()
