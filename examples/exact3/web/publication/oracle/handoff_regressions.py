"""Retest only the non-equivalent survivors, including both ors on line 46."""
import os, subprocess, tempfile
from pathlib import Path

with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as dest:
    env=dict(os.environ,TMPDIR=dest,PUBLICATION_FAST='1')
    cmd=['python3','-B','oracle/mutate.py','handoff']
    subprocess.run(cmd,env=env,check=True)
    source=Path('handoff.lsrk').read_text().splitlines()
    for line,old,new in [(46,' or job.generation',' and job.generation'),
                         (46,' or dev.assets',' and dev.assets'),
                         (46,source[45].strip().split(':')[0][3:],'false'),
                         (47,' or ',' and '),(91,'<=','<')]:
        text=source[line-1].strip()
        assert text.count(old)==1
        bad=text.replace(old,new)
        prefix=source[line-2]+'\n\t'
        text,bad=prefix+text,prefix+bad
        print('checking',line,bad,flush=True)
        result=subprocess.run(cmd+[text,bad],env=env,text=True,capture_output=True)
        assert result.returncode!=0 and 'Error: status ' in result.stderr,result.stderr
