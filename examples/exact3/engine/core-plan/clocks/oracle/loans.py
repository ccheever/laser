"""Private loan tests prompted by the random mutations."""
import os
from pathlib import Path
import subprocess
import re
from replay import source

work = Path(os.environ["TMPDIR"])
file = work/"loans.lsrk"
file.write_text(source()+Path("oracle/loans.lsrk").read_text())
cmd=[os.environ["LASER"],"test",file.name]
log=subprocess.check_output(cmd,cwd=work,text=True,stderr=subprocess.STDOUT)
print(log)
assert re.search(r'2/2 passed',log)
