"""Stage only the K declarations and test bodies used by a bounded sweep."""
import csv
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
from check import (work,root,here,group,source,vectors,validation,access_vectors,
                   access_limits,render,compiler_guard)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def stage(folder):
    cases=[*vectors((here/"requests.tsv").read_text()),*access_vectors((here/"access.tsv").read_text()),
           *validation(),*access_limits()]
    tests=render(cases)
    units=(group/"order").read_text().splitlines()
    joined="\n".join((group/p).read_text() for p in units)
    assert source().endswith(joined)
    (folder/"providers").write_text(source()[:-len(joined)])
    (folder/"tests").write_text(tests)
    for path in [*(group/name for name in units),root/"oracle/native_report.py",here/"once.py",group/"order"]:
        shutil.copyfile(path,folder/path.name)
    return units,dict(staged={p.name:digest(p.read_bytes()) for p in sorted(folder.iterdir())},
                      drivers={str(p.relative_to(root)):digest(p.read_bytes()) for p in [
                          here/"sweep.py",here/"check.py",here/"requests.tsv",here/"access.tsv",
                          root/"oracle/projections.py",root/"oracle/compiler_guard.py",root/"oracle/environment.sh"]},
                      count=len(cases)+1,**compiler_guard.identity())


def main():
    ledger=here/"sweeps.json"
    saved=json.loads(ledger.read_text()) if ledger.is_file() else {}
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        folder=Path(tmp)
        units,identity=stage(folder)
        for unit in units:
            row=saved.get(unit,{})
            if row.get("inputs")==identity:
                assert row["refused"]==row["tried"] and 0<row["tried"]<=40
                print("Validated",unit,row["refused"],flush=True)
                continue
            out=work/(unit+".tsv")
            out.unlink(missing_ok=True)
            cmd=["kmutate",unit,"--root",".","--seed","1","--max","40","--jobs","1","--out",str(out),
                 "--run",'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B once.py']
            status=subprocess.call(cmd,cwd=folder)
            assert status in (0,1) and out.exists()
            rows=list(csv.DictReader(out.open(),delimiter="\t",quoting=csv.QUOTE_NONE))
            assert 0<len(rows)<=40 and all(r["result"]=="refused" for r in rows),[r for r in rows if r["result"]!="refused"][:5]
            compiler_guard.verify({k:identity[k] for k in compiler_guard.identity()})
            saved[unit]=dict(inputs=identity,tried=len(rows),refused=len(rows),seed=1,limit=40,rows=rows)
            ledger.write_text(json.dumps(saved,indent=2)+"\n")


if __name__=="__main__":
    main()
