"""Sweep the session release with the same joined sources as the group replay."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import sys


def digest(g):
    files = [g.work/"cases.lsrk", g.work/"types.lsrk", g.vectors, g.root/"check.sh",
             g.oracle/"setup.py", g.oracle/"sweep.py", g.root/"join.txt"]
    files.extend(g.c.ROOT/name for name in g.inputs)
    files.extend(g.c.ROOT/"oracle"/name for name in ("group.lsrk","group.js"))
    files.extend(sorted((g.c.ROOT/"oracle").glob("*.py")))
    return dict(compiler=os.environ["K_PIN"], files={
        str(f.relative_to(g.c.ROOT)) if f.is_relative_to(g.c.ROOT) else f.name:
        hashlib.sha256(f.read_bytes()).hexdigest() for f in files})


def run(g, focus):
    g.mode="mutant"
    del sys.argv[3:]
    g.replay()
    with tempfile.TemporaryDirectory(dir=g.work) as tmp:
        box=Path(tmp)
        # Each fault gets its own directory. Copy only the actual
        # release inputs and replay driver, not every shared oracle.
        names=[*g.inputs, "types.lsrk", "session/join.txt", "session/check.sh",
               "session/oracle/replay.lsrk", "session/oracle/vectors.txt",
               "oracle/group.lsrk", "oracle/group.js"]
        names.extend("oracle/"+p.name for p in (g.c.ROOT/"oracle").glob("*.py"))
        for name in names:
            target=box/name
            target.parent.mkdir(parents=True,exist_ok=True)
            shutil.copy2(g.c.ROOT/name,target)
        start=digest(g)
        for f in sorted(g.root.glob("*.lsrk")):
            if focus and f.stem not in focus:
                continue
            dst=g.work/(f.stem+".tsv")
            command='CARGO_TARGET_DIR="$KMUTATE_ROOT/target" ./session/check.sh mutant'
            cmd=["kmutate","session/"+f.name,"--root",".","--run",command,
                 "--jobs","2","--max","40","--out",str(dst)]
            r=subprocess.run(cmd,cwd=box)
            trials=g.review.rows(dst)
            assert 0<len(trials)<=40 and r.returncode==int(any(t["result"]=="SURVIVED" for t in trials))
            shutil.copyfile(dst,g.oracle/dst.name)
    if not focus:
        assert start==digest(g), "the release or runner changed during the sweep"
        print(g.review.audit(g.c,"session",False))
        (g.oracle/"mutation-key.json").write_text(json.dumps(digest(g),indent=2)+"\n")
