"""Additional Wasm replay using the imported graph of a full check."""
import gzip
import json
import os
import re
import subprocess
import sys
from pathlib import Path

oracle=Path(__file__).resolve().parent

def snapshots():
    sys.path.insert(0,str(oracle.parents[1]/'oracle'))
    import base_snapshot
    sys.path.pop(0)
    return base_snapshot.check(oracle.parents[1],[])

def replay(work):
    tests=''.join(gzip.decompress((oracle/(stem+'.txt.gz')).read_bytes()).decode()
                  for stem in ['edits','redecode'])
    for name in ['edits','design','lookups','redecode','publication','plan_ops','projection']:
        tests+=(oracle/('guard_'+name+'.lsrk')).read_text()+'\n'
    names=re.findall(r'(?m)^pub fn (test_plan_\w+)\(',tests)
    assert names and len(set(names))==len(names)
    wrapper='\n@export_abi\npub fn plan_semantics_replay() -> u32:\n'
    wrapper+=''.join(f'\tif not {name}(): return {i+1}\n' for i,name in enumerate(names))
    wrapper+='\treturn 0\n'
    (work/'replay.lsrk').write_text((work/'direct.lsrk').read_text()+'\n'+tests+wrapper)
    cmd=[os.environ['LASER'],'build','replay.lsrk','--release','--lean','--target=wasm32','-o','replay.wasm']
    subprocess.run(cmd,cwd=work,check=True)
    script=oracle/'wasm_components.js'
    n=int(subprocess.check_output(['node',script],cwd=work,text=True))
    return dict(components=n,tests=names)

def finish(work, result):
    data=replay(work)
    assert data['components']==result['components']
    assert len(data['tests'])==sum(r['passed'] for r in result['rungs']['2']
        if any(t+'test.lsrk' in r['command'] for t in ('redecode','edits','publication','plan_ops','projection')))
    result['wasm_shared']=data

if __name__=='__main__':
    work=Path(sys.argv[1]).resolve()
    result=json.loads((work/'evidence.json').read_text())
    assert result['ok']
    assert result['compiler_pin']==(os.environ.get('K_PIN') or os.environ['LASER_PIN'])
    assert snapshots()['vendor/base/text.lsrk']['sha256']==result['base_text_sha256']
    finish(work,result)
    print(json.dumps(result['wasm_shared'],indent=2))
