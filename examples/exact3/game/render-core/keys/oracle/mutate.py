"""Link the mutated group against the current Rust replay using the Lean dev build."""
from pathlib import Path
import os
import sys
import subprocess
import tempfile
sys.path.insert(0,str(Path.cwd()/'oracle'))
from group import source
root = Path.cwd()
work = Path(sys.argv[1])
unit = (work/'unit.lsrk').read_text()
suite = (work/'tests.lsrk').read_text()
assert suite.startswith(unit)
with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as d:
    (Path(d)/'tests.lsrk').write_text(source(root/'keys')+suite[len(unit):])
    subprocess.run([os.environ['LASER'],'build','tests.lsrk','--lean','--target=wasm32','-o','tests.wasm'],cwd=d,check=True)
    subprocess.run(['node',root/'oracle/schedule/wasm.js'],cwd=d,check=True,timeout=30)
