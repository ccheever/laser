"""Replay only the family affected by the fault in a private kmutate copy."""
import os, sys, subprocess
from pathlib import Path
import program, replay, document
name=sys.argv[1]
tests=replay.tests(Path('oracle/vectors.txt')).split('@export_abi\n')[1:]
indices=[*range(202,231),*range(238,len(tests)-6)]
if name=='paint': indices=[240]
if name=='admission': indices=range(212)
if name in ('hit','observation','offsets'): indices=range(231,238)
if name in ('row','visitor','handoff'): indices=range(len(tests)-6,len(tests))
if name in ('held','visibility','document'): indices=[]
source=program.source(document=name=='document')+'\n'+'\n'.join('@export_abi\n'+tests[i] for i in indices)+'\n'+program.private()
if name=='document': source+='\n'+document.tests(Path('oracle/vectors.txt'))
if name in ('offsets','paint','forest'):
    import regressions
    source+='\n'+regressions.tests(name)
Path('exercise.lsrk').write_text(source)
subprocess.run([os.environ['LASER'],'build','exercise.lsrk','--target=wasm32','--release','--lean','-o','exercise.wasm'],check=True)
count=int(subprocess.check_output(['node','wasm.js','exercise.wasm'],text=True))
assert count==source.count('pub fn test_apple_')
