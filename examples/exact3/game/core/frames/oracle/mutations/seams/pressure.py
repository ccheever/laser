"""Inject a denied presentation meter without changing the Store provider."""
import os
from pathlib import Path
import subprocess as sp
import sys
import tempfile

oracle=Path(__file__).resolve().parents[2]
sys.path.insert(0,str(oracle))
import owned

laser=os.environ['LASER']
source=(oracle.parent/'readers.lsrk').read_text()
call='gs_meter_open(edit cells:, counted:, limit: 54)'
assert source.count(call)==1
source=source.replace(call,call.replace('54','53'))
test='''from "readers.lsrk" import gc_frames_report

@export_abi
pub fn test_gc_frames_short_meter() -> bool:
	facets fuel
	var words: FixedArray[u64, 15]=fixed_new()
	words[0]=91
	if gc_frames_report(edit words: words.as_mut_slice(), counted: true, reset: false): return false
	return words[0]==91
'''
os.chdir(tempfile.mkdtemp(prefix='short-meter.'))
owned.link('readers')
Path('tests.lsrk').write_text(test)

def build(body):
    Path('readers.lsrk').write_text(body)
    sp.run([laser,'build','tests.lsrk','--target=wasm32','--dev','--lean','-o','tests.wasm'],check=True)

build(source)
run=['node',oracle/'wasm.mjs','1']
sp.run(run,check=True)
if not os.environ.get('KMUTATE_ROOT'):
    sp.run([laser,'test','tests.lsrk'],check=True)
    guard='if not gs_meter_add(bank:, edit cells:, index: 39+i, n: words[i]): return false'
    assert source.count(guard)==1
    build(source.replace(guard,guard.replace('false','true')))
    result=sp.run(run,stdout=sp.PIPE,stderr=sp.STDOUT,text=True)
    if not result.returncode or 'AssertionError [ERR_ASSERTION]: laser_test_gc_frames_short_meter' not in result.stdout:
        sys.exit('Meter fault lacked a named failure\n'+result.stdout)
    print('Short meter refused a substituted success.')
