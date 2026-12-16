"""Run just the faulted module's fixed Rust vectors in its scratch copy."""
from pathlib import Path
import os
import re
import subprocess
import sys

file=Path(sys.argv[1])
source=Path('prefix').read_text()+file.read_text().expandtabs(2)+Path('tests').read_text()
Path('fault.lsrk').write_text(source)
laser=os.environ['LASER']
if sys.argv[2:]==['native']:
    os.execlp(laser,laser,'test','fault.lsrk')
names=re.findall(r'pub fn (test_cli_targets_\w+)\(',source)
assert names
subprocess.run([laser,'build','fault.lsrk','--lean','--release','--target=wasm32',
                *[a for n in names for a in ('--wasm-export','laser_'+n)],'-o','fault.wasm'],check=True)
os.execlp('node','node','wasm.js','fault.wasm',*names)
