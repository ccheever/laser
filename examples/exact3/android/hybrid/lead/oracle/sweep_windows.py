"""Mutation replay for the segmented ABI, using the same Rust transitions."""
from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
from tempfile import TemporaryDirectory
import sweep
import check as c

root = Path.cwd()
work = c.WORK
archive = root/"oracle/mechanical"


def inputs():
    names = ("windows.lsrk", "reconcile.lsrk", "types.lsrk", "text.lsrk", "window_cases.lsrk")
    return [*(work/name for name in names),root.parent/"oracle/group.js"]


def identity():
    digest = hashlib.sha256(os.environ["K_PIN"].encode())
    for path in inputs():
        digest.update(path.read_bytes())
    return digest.hexdigest()


def validate(path, sample=False):
    known = [r for r in sweep.rows(root/"mutation-survivors.tsv") if r["file"]=="windows.lsrk"]
    found = Counter()
    rows = sweep.rows(path)
    assert rows
    lines = (work/"windows.lsrk").read_text().splitlines()
    for row in rows:
        assert row["file"]=="windows.lsrk"
        assert lines[int(row["line"])-1].strip()==row["source"]
        if row["result"]=="SURVIVED":
            found[sweep.key(row)] += 1
        else:
            assert row["result"]=="refused"
    expected = Counter(map(sweep.key,known))
    if sample:
        assert len(rows) <= 40 and not (found-expected), found-expected
    else:
        assert found==expected, (found-expected,expected-found)
    count = sum(found.values())
    return dict(tried=len(rows),refused=len(rows)-count,equivalent=count,sha256=identity())


def audit(fresh):
    file = archive/"windows.tsv"
    if not fresh and (archive/"windows.json").exists():
        old = json.loads((archive/"windows.json").read_text())
        if old["sha256"]==identity():
            result = validate(file)
            assert result==old
            return dict(result, origin="verified archive")
    file = work/"windows.tsv"
    file.unlink(missing_ok=True)
    with TemporaryDirectory(dir=work) as folder:
        for path in inputs():
            shutil.copyfile(path,Path(folder)/path.name)
        test = ('ulimit -t 25 && "$LASER" build window_cases.lsrk --release --lean '
                '--target=wasm32 -o cases.wasm && node group.js windows all')
        cmd = ["kmutate","windows.lsrk","--root",".","--max","40","--jobs",
               "2","--run",test,"--out",str(file)]
        print(*cmd,flush=True)
        status = subprocess.run(cmd,cwd=folder).returncode
        assert status==int(any(r["result"]=="SURVIVED" for r in sweep.rows(file)))
    result = validate(file, sample=True)
    (work/"windows.json").write_text(json.dumps(result,indent=2)+"\n")
    return dict(result, origin="bounded sample")
