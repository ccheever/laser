import os, subprocess, sys, tempfile
from pathlib import Path
from replay import program
with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as tmp:
    path=Path(tmp)/'cases.lsrk'
    path.write_text(''.join(program()))
    sys.exit(subprocess.call([os.environ['LASER'],'test',path]))
