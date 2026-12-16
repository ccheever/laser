"""Attach independent checks only after both the portable and internal builds pass."""
import csv
import hashlib
import json
from pathlib import Path
import sys
from session import root, here, check
from session_sample import sample
from run import compiler_pin

def finish():
    path=root/'evidence.json'
    result=json.loads(path.read_text())
    assert result['ok'] and result['compiler_pin']==compiler_pin()
    assert result['rungs']['1']['wasm']==result['rungs']['2']['passed_per_arm']
    result['internal_session']=check()
    rows=sample()['rows']
    assert len(rows)==10 and all(r['result']=='refused' for r in rows)
    with (root/'mutation-sample.tsv').open() as f:
        cases=list(csv.DictReader(f,delimiter='\t'))
    with (root/'mutation-survivors.tsv').open() as f:
        explained={(r['file'],r['line'],r['change']) for r in csv.DictReader(f,delimiter='\t') if r['reason']}
    survived={(r['file'],r['line'],r['was']+' to '+r['became']) for r in cases if r['result']=='SURVIVED'}
    assert len(cases)==50 and all(r['result'] in ('refused','SURVIVED') for r in cases)
    assert survived==explained
    result['sample']=dict(command='python3 oracle/sweep.py verify',seed=1,per_file=10,
        portable_refused=sum(r['result']=='refused' for r in cases),
        equivalent=len(survived),session_refused=len(rows),
        records=['mutation-cache.json','session-sample.json','mutation-survivors.tsv'])
    snapshots=here.parents[1]/'base/snapshot'
    if snapshots.exists():
        import vendor
        result['base']=vendor.check()
    result['source_sha256']={str(p.relative_to(root)):hashlib.sha256(p.read_bytes()).hexdigest()
        for p in sorted(root.rglob('*')) if p.is_file() and p.suffix in ('.lsrk','.py','.rs','.sh','.txt')}
    path.write_text(json.dumps(result,indent=2)+'\n')
    print('session',result['internal_session']['passed_per_arm'],'sample',result['sample'])

if __name__=='__main__':
    finish()
