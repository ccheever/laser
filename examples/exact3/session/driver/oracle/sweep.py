"""Small deterministic operator sweep in addition to the behavior seeds."""
import csv
import os
from pathlib import Path
import subprocess
import tempfile

os.environ["SES_DRIVER_TYPES"]=str(Path("../types.lsrk").resolve())
target=Path(os.environ["CARGO_TARGET_DIR"])
os.environ["TMPDIR"]=str(target.resolve())
with tempfile.TemporaryDirectory(dir=target) as scratch:
    rows=[]
    for f in Path("sources.order").read_text().split():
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
    with Path("oracle/mutations.tsv").open("w") as stream:
        writer=csv.DictWriter(stream,fieldnames=reader.fieldnames,delimiter="\t",lineterminator="\n")
        writer.writeheader()
        writer.writerows(rows)
    print("Refused",sum(r["result"]=="refused" for r in rows),"of",len(rows))
