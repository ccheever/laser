"""Run from a kmutate working copy against committed vectors."""
from pathlib import Path
import os, subprocess, tempfile
from join import body, src
root = Path(os.environ['CL_GROUP'])
with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as d:
    code=Path(os.environ['CL_PREFIX']).read_text()+body()+Path(os.environ['CL_CASES']).read_text()
    path=Path(d)/'mutant.lsrk'
    path.write_text(code)
    raise SystemExit(subprocess.run([os.environ['LASER'],'test',path],cwd=d).returncode)
