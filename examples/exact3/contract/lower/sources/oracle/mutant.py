"""Run from a kmutate copy. The staged test file includes all dependencies."""
from focus import focus
from pathlib import Path
import os, subprocess, tempfile
with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as d:
    code=Path('template').read_text().replace('// MUTANT',Path(os.environ['CL_FILE']).read_text())
    code=focus(code,Path(os.environ["CL_FILE"]).stem)
    path=Path(d)/'mutant.lsrk'
    path.write_text(code)
    raise SystemExit(subprocess.run([os.environ['LASER'],'test',path],cwd=d).returncode)
