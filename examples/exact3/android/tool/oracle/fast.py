"""The kmutate --fast stage: sample.py's focused program, built without the Lean pass.

Lean only refuses programs; it never changes what one computes, so a fault
this stage refuses the whole sample.py command refuses as well.
usage: python3 -B oracle/fast.py GROUP   (run in the crate copy)
"""
from pathlib import Path
import os, subprocess, sys, tempfile
sys.path.insert(0, 'oracle')
scope = {'__name__': 'fast'}
text = Path('oracle/sample.py').read_text()
exec(compile(text.replace('\ncheck(sys.argv[1])', '\n'), 'oracle/sample.py', 'exec'), scope)
code = scope['focused'](sys.argv[1])
with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as tmp:
    src = Path(tmp)/'sample.lsrk'
    wasm = Path(tmp)/'sample.wasm'
    src.write_text('\n'.join(code).expandtabs(2))
    subprocess.run([os.environ['LASER'], 'build', src, '--target=wasm32', '-o', wasm], check=True)
    subprocess.run(['node', 'oracle/wasm.js', wasm], check=True, timeout=60)
