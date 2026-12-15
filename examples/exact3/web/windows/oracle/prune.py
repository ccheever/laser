"""Run one test binary and release its space in a constrained Cargo target."""
from pathlib import Path
import os, subprocess, sys
exe=Path(sys.argv[1]).resolve()
root=Path(os.environ['CARGO_TARGET_DIR']).resolve()
code=subprocess.run(sys.argv[1:]).returncode
if root in exe.parents and ('exact-static-web' in exe.parts or exe.parent.name=='deps'):
    exe.unlink(missing_ok=True)
sys.exit(code)
