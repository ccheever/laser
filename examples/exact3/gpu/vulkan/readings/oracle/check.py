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

group.main()
import judge
saved = Path("evidence.json")
data = json.loads(saved.read_text())
data["admission"] = judge.check()
data["commands"] = group.commands
saved.write_text(json.dumps(data,indent=2)+"\n")
