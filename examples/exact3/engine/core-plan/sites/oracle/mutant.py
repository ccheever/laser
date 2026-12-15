"""Run committed answers against one fault in a disposable copy."""
from pathlib import Path
import os, subprocess, sys, tempfile
from join import join
from vectors import clock_suite, suite
laser=os.environ['LASER']
with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as tmp:
    path=Path(tmp)/'fault.lsrk'
    if sys.argv[1]=='clock':
        path.write_text(Path('clock.lsrk').read_text()+clock_suite())
    else:
        path.write_text(join(Path(os.environ['CP_SCHEMA']))+suite())
    sys.exit(subprocess.call([laser,'test',str(path)],cwd=tmp))
