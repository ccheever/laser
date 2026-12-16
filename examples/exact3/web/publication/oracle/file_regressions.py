"""Recheck the three non-equivalent survivors at their exact source lines."""
from pathlib import Path
import os, subprocess, tempfile

with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as work:
    env=dict(os.environ,TMPDIR=work)
    cmd=['python3','-B','oracle/mutate.py','files']
    subprocess.run(cmd,check=True,env=env)
    lines=Path('files.lsrk').read_text().splitlines(keepends=True)
    for line,old,new in [(161,'order<0','order<=0'),(220,'c<0','false'),(341,'n<0','false')]:
        before=''.join(lines[line-2:line])
        assert before.count(old)==1
        print('files.lsrk',line,flush=True)
        subprocess.run(cmd+[before,before.replace(old,new)],check=True,env=env)
