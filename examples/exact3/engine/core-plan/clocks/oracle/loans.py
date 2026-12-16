"""Private loan tests prompted by the random mutations."""
import json
import os
from pathlib import Path
import subprocess
from replay import source

work = Path(os.environ["TMPDIR"])
file = work/"extra_probes.lsrk"
tests=Path("oracle/loans.lsrk").read_text()+Path("oracle/guards.lsrk").read_text()
file.write_text(source()+tests)
cmd=[os.environ["LASER"],"test",file.name,"--json"]
log=subprocess.check_output(cmd,cwd=work,text=True,stderr=subprocess.STDOUT)
report=json.loads(log)
n=tests.count("pub fn test_")
entry,=report["entries"]
assert report["ok"] and report["test_report_version"]==2 and report["entry_errors"]==0
assert entry["status"]=="complete" and n and n==report["passed"]==len(entry["tests"])
print(f"{n}/{n} passed")
