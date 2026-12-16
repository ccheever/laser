"""First run the fixed replay on Wasm. Only survivors need native compilation."""
from pathlib import Path
import os, subprocess, sys

source=Path('prefix').read_text()+Path('mutant.lsrk').read_text()
Path('tests.lsrk').write_text(source+'\n'+Path('suffix').read_text())
laser=os.environ['LASER']
subprocess.run([laser,'build','tests.lsrk','--target=wasm32','--release','--lean','-o','tests.wasm'],check=True)
subprocess.run(['node','wasm.js'],check=True)
if sys.argv[1]=='full':
    subprocess.run([laser,'test','tests.lsrk','--json'],check=True)
