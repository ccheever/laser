import os, re, subprocess, sys
from pathlib import Path
test=sys.argv[1]+'_test.lsrk'
names=re.findall(r'^pub fn (test_cli_\w+)\(',Path(test).read_text(),re.M)
assert names
exports=[arg for name in names for arg in ['--wasm-export','laser_'+name]]
subprocess.run([os.environ['LASER'],'build',test,'--lean','--release','--target=wasm32',*exports,'-o','mutant.wasm'],check=True)
subprocess.run(['node','wasm.js','mutant.wasm',*names],check=True)
