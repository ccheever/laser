"""Sweep the small imported module in isolation. Cache the entire replay input."""
from pathlib import Path
import csv
import hashlib
import json
import os
import shutil
import subprocess
import sys
import tempfile
import compiler_guard
import shared_checks as h


def check(name, *, verify_only=False):
    h.configure(name)
    h.work.mkdir(exist_ok=True,parents=True)
    receipt=h.root/"shared"/(name+"-evidence.json")
    source=Path(h.files[1]).name
    with tempfile.TemporaryDirectory(dir=h.work) as tmp:
        folder=Path(tmp)
        h.prepare(folder)
        for f in ("seam_once.py","native_report.py","wasm.js"):
            shutil.copyfile(h.root/"oracle"/f,folder/f)
        def digest(path):
            return hashlib.sha256(path.read_bytes()).hexdigest()
        pin=compiler_guard.identity()
        inputs=dict(**pin,seed=1,limit=40,files={p.name:digest(p) for p in sorted(folder.iterdir())},
                    scripts={p:digest(h.root/"oracle"/p) for p in ["environment.sh","compiler_guard.py"]})
        trial=h.work/"trial.json"
        target=h.work/"mutations.tsv"
        launcher=digest(h.root/"oracle"/"seam_sweep.py")
        for path in ([receipt] if verify_only else [receipt,trial]):
            if not path.is_file():continue
            report=json.loads(path.read_text())
            if report["inputs"]==inputs:
                rows=report["rows"]
                launcher=report["launcher"]
                break
        else:
            if verify_only:raise ValueError("stale seam sweep for "+name)
            cmd='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B seam_once.py '+h.entry+" "+str(h.count)
            target.unlink(missing_ok=True)
            status=subprocess.call(["kmutate",source,"--root",".","--seed","1","--max","40","--jobs","1",
                                    "--fast",cmd+" fast","--run",cmd,"--out",target],cwd=folder)
            if status not in (0,1):raise RuntimeError(name)
            rows=list(csv.DictReader(target.open(),delimiter="\t",quoting=csv.QUOTE_NONE))
            for row in rows:
                assert row["file"]==source
                row["file"]=h.files[1]
            trial.write_text(json.dumps(dict(launcher=launcher,inputs=inputs,rows=rows),indent=2)+"\n")
        assert 0<len(rows)<=40
        with target.open("w") as stream:
            writer=csv.DictWriter(stream,fieldnames=rows[0],delimiter="\t",quoting=csv.QUOTE_NONE,quotechar=None)
            writer.writeheader()
            writer.writerows(rows)
        summary=h.audit(target)
        if verify_only:
            if summary!=report["kmutate"]:raise ValueError("inconsistent seam result "+name)
            compiler_guard.verify(pin)
            return summary
        checks=h.verify()
        compiler_guard.verify(pin)
        receipt.write_text(json.dumps(dict(launcher=launcher,inputs=inputs,rows=rows,kmutate=summary,**checks),indent=2)+"\n")
        print(name,summary,flush=True)


if __name__=="__main__":
    for name in sys.argv[1:]:check(name)
