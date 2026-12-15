"""Run one seeded K change against the same committed vectors, in a fresh directory."""
import os, sys, tempfile, subprocess
from pathlib import Path
import json
from join import join
from run import tests

files = sys.argv[1:]
src = join(files) + tests(json.loads(Path('oracle/vectors.json').read_text()))
with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as d:
    unit = Path(d)/'mutant.lsrk'
    unit.write_text(src)
    wasm = Path(d)/'mutant.wasm'
    subprocess.run([os.environ['LASER'],'build',unit,'--release','--lean','--target=wasm32','-o',wasm,'--json'], check=True, stdout=subprocess.DEVNULL)
    try:
        subprocess.run(['node','oracle/wasm.js',wasm],check=True,timeout=6)
    except subprocess.TimeoutExpired:
        with open(Path(os.environ['TMPDIR'])/'mutation-timeouts.log','a') as f: print(files,file=f)
        raise
