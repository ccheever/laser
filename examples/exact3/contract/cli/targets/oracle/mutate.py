"""Reassemble a faulted group without reading a source outside its copy."""
from pathlib import Path
import os

root = Path.cwd()
source = (root/'prefix').read_text()
for name in (root/'ORDER').read_text().split():
    source += '\n'+(root/name).read_text().expandtabs(2)
source += (root/'tests').read_text()
(root/'mutation.lsrk').write_text(source)
import re
import subprocess
names=re.findall(r'pub fn (test_cli_targets_\w+)\(',source)
assert len(names)>200
subprocess.run([os.environ['LASER'],'build','mutation.lsrk','--lean','--release','--target=wasm32',
                *[a for n in names for a in ('--wasm-export','laser_'+n)],'-o','mutation.wasm'],check=True)
os.execlp('node','node','wasm.js','mutation.wasm',*names)
