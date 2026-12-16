"""Replay the immutable fixed vectors in Wasm before the native sweep."""
from pathlib import Path
import os
import re
import subprocess
import sys

module=sys.argv[1]
test=module+'_test.lsrk'
names=re.findall(r'^pub fn (test_cli_\w+)\(\) -> bool:',Path(test).read_text(),re.M)
assert len(names)==Path(test).read_text().count('pub fn test_')>0
exports=[s for name in names for s in ['--wasm-export','laser_'+name]]
subprocess.run([os.environ['LASER'],'build',test,'--release','--lean',
                '--target=wasm32',*exports,'-o','vectors.wasm'],check=True)
actual=subprocess.check_output(['node','wasm.js','vectors.wasm',*names],text=True)
assert actual.splitlines()==names
