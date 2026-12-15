"""Run a single K replay against the committed oracle from a kmutate copy."""
import subprocess,sys,tempfile,os
from pathlib import Path
files={'work':['lib','oracle/work','oracle/counts']}
with tempfile.TemporaryDirectory() as tmp:
    path=Path(tmp)/'wb.lsrk'
    path.write_text('\n'.join(Path(f+'.lsrk').read_text() for f in files[sys.argv[1]]))
    subprocess.run([os.environ['LASER'],'test',path],check=True)
