"""Replay the sealed vectors in a single mutated Wasm build."""
import os, subprocess
from pathlib import Path

source='\n'.join(Path(f).read_text() for f in Path('order').read_text().split())
Path('symbols.lsrk').write_text(source+'\n'+Path('deps.txt').read_text())
args=[os.environ['LASER'],'build','symbols.lsrk','--release','--lean','--target=wasm32']
for name in Path('exports').read_text().split():
    args.extend(['--wasm-export','laser_'+name])
subprocess.run([*args,'-o','symbols.wasm'],check=True,stdout=subprocess.DEVNULL)
subprocess.run(['node','wasm.js'],check=True)
