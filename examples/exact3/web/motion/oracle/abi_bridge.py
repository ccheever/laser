"""Compile the current ABI, link to the independently built K session in JS."""
import os
from pathlib import Path
import subprocess
import tempfile
from join import source, DECL

def module():
    body=source()
    declarations=list(DECL.finditer(body))
    names={'wm_flag','WM_HEADER','MOTION_NONE','motion_gesture_constants',
           'MOTION_GESTURE_SWIPE_KNEE','MOTION_GESTURE_SWIPE_RESISTANCE',
           'MOTION_GESTURE_SWIPE_EDGE','MOTION_GESTURE_SLOP'}
    constants=''.join(body[d.start():declarations[i+1].start()] for i,d in enumerate(declarations) if d[1] in names)
    return constants+'\n'.join(Path(p+'.lsrk').read_text() for p in ['codec','oracle/abi_bridge','abi','oracle/abi_private'])

with tempfile.TemporaryDirectory() as tmp:
    path=Path(tmp)/'caller.lsrk'
    path.write_text(module())
    binary=path.with_suffix('.wasm')
    session=Path(os.environ['CARGO_TARGET_DIR'])/'wm/k/wasm32-unknown-unknown/release/exact_web_motion.wasm'
    subprocess.run([os.environ['LASER'],'build',path,'--release','--lean','--target=wasm32','-o',binary],check=True)
    subprocess.run(['node','oracle/abi_bridge.mjs',binary,session],check=True,timeout=300)
