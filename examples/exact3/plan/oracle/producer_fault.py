"""Rebuild one producer replay against the pinned trace in a kmutate copy."""
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

root=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(root/'codec/oracle'))
from source import source

path=Path(sys.argv[1])
folder=root/path.parent
oracle=folder/'oracle'
trace=Path(os.environ['PLAN_PRODUCER_VECTORS'])
proof=json.loads((folder/'evidence.json').read_text())
assert proof['ok'] and proof['compiler_pin']==os.environ['K_PIN']

def literal(name,digest):
    data=(trace/(name+'.bin')).read_bytes()
    assert hashlib.sha256(data).hexdigest()==digest
    return 'b"'+''.join('\\x%02x'%x for x in data)+'"'

if folder.name=='builder':
    scenario=literal('scenario',proof['scenario']['sha256'])
    entry='const PLAN_SCENARIO: Slice[u8]='+scenario+'\n'
    entry+='\n'.join((oracle/(n+'.lsrk')).read_text() for n in ('scenario','rows','finish','intern','bounds'))
    data=literal('intern',proof['pool_calls']['sample'])
    entry+=f"""
pub fn test_plan_builder_pools() -> bool:
	facets no_gc, fuel
	return plan_builder_observe({data})==0
"""
elif path.stem in ('arguments','admission','decoded','readers','write'):
    sample=literal('admit',proof['admit']['sha256'])
    entry='const PLAN_ADMIT_TRACE: Slice[u8]='+sample+'\n'
    entry+=(oracle/'admit.lsrk').read_text()+'\n'+(oracle/'admit_test.lsrk').read_text()
elif path.stem=='body':
    sample=literal('guard',proof['guard']['sha256'])
    entry='const PLAN_GUARD_TRACE: Slice[u8]='+sample+'\n'
    entry+=(oracle/'guard.lsrk').read_text()+'\n'+(oracle/'guard_test.lsrk').read_text()
else:
    assert folder.name=='collection'
    name={'diagnostics':'messages','write_sites':'sites','pointers':'pointers','frame':'frame','declaration':'frame'}[path.stem]
    sym={'messages':'PLAN_MESSAGES_TRACE','sites':'PLAN_SITE_TRACE','pointers':'PLAN_POINTER_TRACE','frame':'PLAN_FRAME_TRACE'}[name]
    entry='const '+sym+': Slice[u8]='+literal(name,proof[name]['sha256'])+'\n'
    entry+=(oracle/(name+'.lsrk')).read_text()

tests=re.findall(r'(?m)^pub fn (test_plan_\w+)\(',entry)
assert tests
body=source(entry)
body+='\npub fn plan_producer_fault() -> u32:\n\tfacets no_gc, fuel\n'
for i,name in enumerate(tests,1):
    body+=f'\tif not {name}(): return {i}\n'
with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as d:
    (Path(d)/'fault.lsrk').write_text(body+'\treturn 0\n')
    output=subprocess.check_output([os.environ['LASER'],'run','fault.lsrk','--entry','plan_producer_fault','--release'],cwd=d,text=True)
    if int(output.strip()):
        sys.exit(tests[int(output.strip())-1])
