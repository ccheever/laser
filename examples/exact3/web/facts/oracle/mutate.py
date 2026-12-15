"""Rebuild one changed owner and check every original vector on Wasm."""
from pathlib import Path
import os
import subprocess
from replay import module, replay

root = Path(__file__).resolve().parents[1]
src = Path.cwd()/'changed.lsrk'
wasm = src.with_suffix('.wasm')
tests = replay(root)
src.write_text(module(root,Path.cwd())+tests)
subprocess.run([os.environ['LASER'],'build',src,'--release','--lean','--target=wasm32','-o',wasm],check=True)
subprocess.run(['node',root/'oracle/wasm.mjs',wasm,str(tests.count('pub fn test_'))],check=True,timeout=10)
