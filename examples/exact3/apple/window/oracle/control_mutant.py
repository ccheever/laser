from pathlib import Path
import os, subprocess
Path('exercise.lsrk').write_text(Path('entry.lsrk').read_text()+'\n'+Path('test.lsrk').read_text())
subprocess.run([os.environ['LASER'],'build','exercise.lsrk','--release','--lean','--target=wasm32','-o','exercise.wasm'],check=True)
assert int(subprocess.check_output(['node','wasm.js','exercise.wasm'],text=True))==1
