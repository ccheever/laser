"""Record only this consumer's inputs and verify them on every run."""
import csv
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

from run import root, names


def sweep(name, renew=False):
    table = root / (name+".tsv")
    receipt = root / (name+".json")
    inputs = ["assistive.lsrk", name+".fixed", name+".rs", "common.rs",
              "run.py", "fast.py", "fixed.js", "sweep.py"]
    if name == "paint":
        inputs.append("paint.lsrk")
    target = Path(os.environ["RUST_TREE"]) / "android/hybrid/tests" / ("defect_"+names[name]+".rs")
    cmd = ["kmutate", name+".lsrk", "--root", ".", "--fast", "python3 fast.py "+name,
           "--run", 'TMPDIR="$KMUTATE_ROOT" python3 run.py '+name+" 4096",
           "--max", "40", "--jobs", "2"]
    if renew:
        with tempfile.TemporaryDirectory(dir=os.environ["TMPDIR"]) as tmp:
            for item in inputs:
                (Path(tmp)/item).write_bytes((root/item).read_bytes())
            out = Path(tmp).parent / (name+".tsv")
            out.unlink(missing_ok=True)
            rc = subprocess.run(cmd+["--out",str(out)],cwd=tmp).returncode
            assert rc in (0,1) and out.is_file()
            table.write_bytes(out.read_bytes())
    hashes = {p.name:hashlib.sha256(p.read_bytes()).hexdigest()
              for p in [root/i for i in inputs]+[target,table]}
    data = dict(compiler=os.environ["K_PIN"],inputs=hashes,command=cmd)
    if renew:
        receipt.write_text(json.dumps(data,indent=2,sort_keys=True)+"\n")
    assert json.loads(receipt.read_text()) == data, name+" sweep inputs changed"
    rows = list(csv.DictReader(table.read_text().splitlines(),delimiter="\t"))
    assert len(rows)==40
    survivors = [r for r in rows if r["result"]!="refused"]
    for r in survivors:
        key = "\t".join([r[k] for k in ("file","line","was","became")])+"\t"
        assert key in (root/"equivalent.tsv").read_text(), r
    return dict(tried=len(rows),refused=len(rows)-len(survivors),equivalent=len(survivors))


if __name__=="__main__":
    print(sweep(sys.argv[1],renew=True))
