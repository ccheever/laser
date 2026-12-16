"""In kmutate scratch, compile each changed projection against the same providers."""
import os
from pathlib import Path
import re
import subprocess

body=re.sub(r'(?m)^from .*\n','',Path('plan_ops.lsrk').read_text())
Path('check.lsrk').write_text(Path('prefix').read_text()+body+Path('suffix').read_text())
output=subprocess.check_output([os.environ['LASER'],'run','check.lsrk','--entry','plan_projection_check'],text=True)
assert output.strip()=='0',output
