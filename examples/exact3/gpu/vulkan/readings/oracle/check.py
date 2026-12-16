"""Keep the lead's group runner and extend it with the readings checks."""
import json
import os
from pathlib import Path
import subprocess
import sys

sys.path.insert(0, str(Path("../oracle").resolve()))
import group
import fault_run

if sys.version_info < (3, 10):
    def paired(a, b, *, strict=False):
        if strict and len(a) != len(b):
            raise ValueError("unequal numbers of call names and vectors")
        return zip(a, b)
    group.zip = paired

import judge
import flow
saved = Path("evidence.json")
old = json.loads(saved.read_text()) if saved.exists() else {}
group.main()
data = json.loads(saved.read_text()) if group.mode!="test" else {}
if old and group.mode!="test":
    saved.write_text(json.dumps(old,indent=2)+"\n")
data["cache"] = flow.cache(old.get("cache",{}))
data["launch"] = flow.launches(old.get("launch",{}))
data["frames"] = flow.frames(old.get("frames",{}))
data["attempt"] = flow.attempts(old.get("attempt",{}))
data["admission"] = judge.check()
data["commands"] = group.commands
if group.mode!="test":
    saved.write_text(json.dumps(data,indent=2)+"\n")
