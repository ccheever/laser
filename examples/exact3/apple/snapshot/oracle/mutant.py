"""Replay only the family affected by the fault in a private kmutate copy."""
import os, sys, subprocess
from pathlib import Path
import program, replay
name=sys.argv[1]
tests=replay.tests(Path('oracle/vectors.txt')).split('@export_abi\n')[1:]
indices={'admission':range(212),'forest':range(202,len(tests)),
         'geometry':range(202,len(tests)), 'observation':[231]}[name]
Path('exercise.lsrk').write_text(program.source()+'\n'+'\n'.join(tests[i] for i in indices))
env=os.environ.copy()
if sys.platform=='darwin': env['CCC_OVERRIDE_OPTIONS']='x-fuse-ld=lld'
sys.exit(subprocess.call([env['LASER'],'test','exercise.lsrk','--json'],env=env))
