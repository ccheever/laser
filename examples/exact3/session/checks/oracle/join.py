"""Run the lead's joined build with all published groups and private output."""
import json
import os
from pathlib import Path
import sys
import tempfile

group=Path.cwd()
session=group.parent
sys.path.insert(0,str(session/"oracle"))
from combined import joined
from index import plan

with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as d:
    work=Path(d)/"exact3/session"
    work.mkdir(parents=True)
    # Only named inputs are linked. joined.json must be a new file here.
    for name in ("oracle","shared","types.lsrk","registry_join.lsrk","GROUPS.tsv"):
        (work/name).symlink_to(session/name)
    for name in ("base","contract"):
        (work.parent/name).symlink_to(session.parent/name)
    os.chdir(work)
    try:
        groups=[]
        for name in plan():
            src=session/name
            if (src/"sources.order").exists() or any(src.glob("*.lsrk")):
                (work/name).symlink_to(src,target_is_directory=True)
                groups.append(name)
        result=joined(groups)
        if not result["ok"] and "editing" in groups:
            subset=joined(groups[:groups.index("editing")])
            result["through_jobs"]=subset
    finally:
        os.chdir(group)
Path("oracle/steer-join.json").write_text(json.dumps(result,indent=2)+"\n")
if not result["ok"]:
    raise SystemExit(1)
