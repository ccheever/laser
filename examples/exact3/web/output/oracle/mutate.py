"""Assemble the mutated checkout, then run all committed vectors on Wasm."""
import os,subprocess
from pathlib import Path as P
from replay import tests
from stage import stage

w=P(os.environ['TMPDIR'])
w.mkdir(exist_ok=True,parents=True)
source=stage(w,P(os.environ.get('WEB_OUTPUT_PARENT','..')))
suite='\n'.join(tests({}))
names=suite.count('pub fn test_web_')
assert names>0
(w/'webtests.lsrk').write_text(source+'\n'+suite.replace('pub fn test_web_','@export_abi\npub fn test_web_'))
subprocess.run([os.environ['LASER'],'build',w/'webtests.lsrk','--target=wasm32','-o',w/'webtests.wasm'],check=True)
assert int(subprocess.check_output(['node','oracle/wasm.cjs',w/'webtests.wasm']))==names
