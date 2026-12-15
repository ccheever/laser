"""Private loan tests prompted by the random mutations."""
import os
from pathlib import Path
import subprocess
from replay import source

work = Path(os.environ["TMPDIR"])
file = work/"extra_probes.lsrk"
tests=Path("oracle/loans.lsrk").read_text()+Path("oracle/guards.lsrk").read_text()
file.write_text(source()+tests)
cmd=[os.environ["LASER"],"test",file.name]
log=subprocess.check_output(cmd,cwd=work,text=True,stderr=subprocess.STDOUT)
print(log)
n=tests.count("pub fn test_")
assert n and f"{n}/{n} passed" in log
