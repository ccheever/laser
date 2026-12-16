"""Both scratch executables must reproduce the original harvested answers."""
from pathlib import Path
import os
import re
import subprocess

out=Path(os.environ['TMPDIR'])
for name,filters,words in [('queries',[], 'DEV|PRESS|CAPSULE|HOLD'),('topics',['logical_contacts'],'SLOT|ANCHOR|TRIM')]:
    log=subprocess.check_output([out/('adapter-'+name),*filters,'--nocapture','--test-threads=1'],text=True)
    pattern=rf'(?:{words}) .*'
    expected=re.findall(pattern,(out/(name+'.log')).read_text())
    assert expected and re.findall(pattern,log)==expected, name
    (out/('adapter-'+name+'.log')).write_text(log)
