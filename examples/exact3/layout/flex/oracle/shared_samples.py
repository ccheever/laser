"""Bind the recorded cross-crate mutation samples to the exact borrower inputs."""
import csv
import hashlib
import json
import os
from pathlib import Path
import sys
from seams import api_files
from workspace import LASER, OUT


def manifest(names):
    inputs = {Path("shared.lsrk"), Path("oracle/workspace.py"), Path("oracle/seams.py"),
              Path("oracle/seam_audit.py"), Path("shared/kmutate.tsv"),
              Path("shared/mutation-survivors.tsv")}
    for name in names:
        inputs.update(api_files(name))
        inputs.update(Path("shared", f) for f in [name+".lsrk",name+".mjs","test_"+name+".lsrk"])
    return dict(compiler_pin=os.environ.get("K_PIN") or os.environ["LASER_PIN"],
                compiler_sha256=hashlib.sha256(Path(LASER).read_bytes()).hexdigest(),
                command="python3 -Bu oracle/seam_audit.py NAME", seed=1, maximum=40, modules=names,
                sha256={str(p):hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(inputs)})


def verify(record=False):
    names = ["flow","solver","provider"]
    path = Path("shared/cross-samples.json")
    samples = Path("shared/kmutate.tsv")
    files = ["shared/"+name+".lsrk" for name in names]
    keys = ["file","line","was","became","result"]
    with samples.open() as f:
        rows = list(csv.DictReader(f,delimiter="\t"))
    if record:
        rows = [r for r in rows if r["file"] not in files]
        for name in names:
            with (OUT/("shared-"+name+".tsv")).open() as f:
                rows.extend({k:r[k] for k in keys} for r in csv.DictReader(f,delimiter="\t"))
    with Path("shared/mutation-survivors.tsv").open() as f:
        reasons = list(csv.DictReader(f,delimiter="\t"))
    for filename in files:
        sample = [r for r in rows if r["file"]==filename]
        assert len(sample)==40
        for r in sample:
            assert r["result"] in ("SURVIVED","refused")
            matches = [v for v in reasons if all(v[k]==r[k] for k in keys[:-1]) and v["equivalence"]]
            assert len(matches)==int(r["result"]=="SURVIVED"), r
    if record:
        with samples.open("w") as f:
            writer = csv.DictWriter(f,fieldnames=keys,delimiter="\t",lineterminator="\n")
            writer.writeheader()
            writer.writerows(rows)
        path.write_text(json.dumps(manifest(names),indent=2)+"\n")
    assert manifest(names)==json.loads(path.read_text()), "repeat affected shared samples"
    print("verified cross-crate sample inputs",names,flush=True)


if __name__=="__main__":
    verify("--record" in sys.argv)
