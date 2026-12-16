"""Run a single seeded fault against the same replay on Wasm."""
from check import P, suites, run, laser
import os, sys
name=sys.argv[1]
text,cases=next((body,cases) for suite,body,cases,_ in suites() if suite==name)
base=P(os.environ['KMUTATE_ROOT'])
path=base/'fault.lsrk'
wasm=base/'fault.wasm'
path.write_text(text+'\n'+cases)
run(laser,'build',path,'--target=wasm32','--lean','--dev','-o',wasm)
import subprocess
result=subprocess.run([os.environ.get('CE_PROJECTION_NODE','node'),'oracle/wasm.js',str(wasm)],timeout=120,capture_output=True,check=True)
assert int(result.stdout)==cases.count('pub fn test_ce_')>0
