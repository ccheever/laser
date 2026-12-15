"""Build the joined K from the current copy and compare the two Wasm streams."""
import os
import subprocess
import tempfile
from pathlib import Path
from join import source

with tempfile.TemporaryDirectory() as tmp:
    path = Path(tmp)
    src = path/'webmotion.lsrk'
    src.write_text(source())
    wasm = path/'webmotion.wasm'
    mod = 'wasm32-unknown-unknown/release/exact_web_motion.wasm'
    ref = Path(os.environ['CARGO_TARGET_DIR'])/mod
    subprocess.run([os.environ['LASER'],'build',src,'--release','--lean',
                    '--target=wasm32','--wasm-ld-arg','-z','--wasm-ld-arg','stack-size=1048576','--wasm-shim','oracle/adapter/wasm.c',
                    '-o',wasm],check=True)
    subprocess.run(['node','oracle/wasm.mjs',ref,wasm,path/'captured'],timeout=20,check=True)
    assert (path/'captured').read_bytes()==Path('oracle/wasm.jsonl').read_bytes()
