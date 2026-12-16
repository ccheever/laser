import os,sys,subprocess
from pathlib import Path
import extra
source=extra.source(sys.argv[1])
Path('small.lsrk').write_text(source)
subprocess.run([os.environ['LASER'],'build','small.lsrk','--target=wasm32','--release','--lean','-o','small.wasm'],check=True)
count=int(subprocess.check_output(['node','wasm.js','small.wasm'],text=True))
assert count==source.count('pub fn test_apple_')
if len(sys.argv)>2:
    subprocess.run([os.environ['LASER'],'test','small.lsrk'],check=True)
