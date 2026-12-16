"""Replay the affected family in a private kmutate copy, with no Rust build."""
import os, sys, subprocess
from pathlib import Path
import program, replay
from test_reports import checked

name=sys.argv[1]
tests=replay.tests(Path('oracle/vectors.txt')).split('@export_abi\n')[1:]
if name=='held':
    selected=[body for body in tests if 'apple_snapshot_cached(' in body]
    assert selected
    private=Path('oracle/held_private.lsrk').read_text()
else:
    indices={'admission':range(212),'forest':range(202,len(tests)),
             'geometry':range(202,len(tests)), 'observation':range(231,len(tests)),
             'visitor':range(231,len(tests)), 'row':range(231,len(tests))}[name]
    selected=[tests[i] for i in indices]
    private=program.private()
source=program.source()+'\n'+'\n'.join('@export_abi\n'+test for test in selected)+'\n'+private
Path('exercise.lsrk').write_text(source)
if sys.argv[2:]==['fast']:
    subprocess.run([os.environ['LASER'],'build','exercise.lsrk','--target=wasm32','--release','--lean','-o','exercise.wasm'],check=True)
    count=int(subprocess.check_output(['node','wasm.js','exercise.wasm'],text=True))
else:
    if sys.platform=='darwin': os.environ['CCC_OVERRIDE_OPTIONS']='x-fuse-ld=lld'
    output=subprocess.check_output([os.environ['LASER'],'test','exercise.lsrk','--json',
                                    '--native-timeout-ms','3600000'],text=True)
    count=checked(output,['exercise.lsrk'])['passed']
assert count==source.count('pub fn test_apple_')
