"""Refuse hand-written faults separately. Require a named failure, never a timeout."""
from faults import wasm_faults,audit_faults
from pathlib import Path
import subprocess as sp
import sys,os,re,json

refused=[]
for i,(before,after,tag) in enumerate(wasm_faults+audit_faults):
    if 'audit' in sys.argv and i<len(wasm_faults): continue
    p=sp.run([sys.executable,'-B','oracle/mutate.py','single',str(i)],
             stdout=sp.PIPE,stderr=sp.STDOUT,text=True)
    if i>=len(wasm_faults):
        result=json.loads(p.stdout)
        name=result['test']
        assert result['pilot']!='Ok(1)' and result['o3_success'] and result['checked_success']
        for arm in ('native-o3','native-asan-ubsan'):
            assert result[arm]!=name+' 0 1',result
    else:
        found=re.search(r'Error: (laser_test_web_records_\w+)',p.stdout)
        assert found,p.stdout[:1200]
        name=found[1]
        result=dict(test=name)
    assert p.returncode and name.removeprefix('laser_').startswith('test_web_records_'+tag),(i,tag,p.stdout[:1200])
    print(i,name,flush=True)
    refused.append(dict(before=before,after=after,**result))
if 'audit' in sys.argv:
    print(json.dumps(refused))
else:
    Path('seeds.json').write_text(json.dumps(dict(compiler=os.environ['LASER_PIN'],refused=refused),indent=2)+'\n')
