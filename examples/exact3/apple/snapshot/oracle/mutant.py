"""Replay only the family affected by the fault in a private kmutate copy."""
import os, sys, subprocess
from pathlib import Path
import program, replay
name=sys.argv[1]
tests=replay.tests(Path('oracle/vectors.txt')).split('@export_abi\n')[1:]
indices={'admission':range(212),'forest':range(202,len(tests)),
         'geometry':range(202,len(tests)), 'observation':range(231,len(tests)), 'visitor':range(231,len(tests)), 'row':range(231,len(tests))}[name]
source=program.source()+'\n'+'\n'.join('@export_abi\n'+tests[i] for i in indices)+'\n'+program.private()
Path('exercise.lsrk').write_text(source)
subprocess.run([os.environ['LASER'],'build','exercise.lsrk','--target=wasm32','--release','--lean','-o','exercise.wasm'],check=True)
count=int(subprocess.check_output(['node','wasm.js','exercise.wasm'],text=True))
assert count==source.count('pub fn test_apple_')
