"""Distinguish current isolated mutation samples from historical trials."""
import hashlib
import json
from pathlib import Path as P

def verify(compiler):
    logs=json.loads(P('oracle/sweeps.json').read_text())
    current={}
    historical=[]
    for part,record in sorted(logs.items()):
        hashes=record['contents']
        if record['laser']!=compiler or any(
            not P(path).is_file() or hashlib.sha256(P(path).read_bytes()).hexdigest()!=expected
            for path,expected in hashes.items()
        ):
            historical.append(part)
            continue
        required={part+'.lsrk','check.sh','oracle/check.py','oracle/fault.py',
                  'oracle/vectors.json','../types.lsrk'}
        required.update(str(p) for p in P('vendor').rglob('*.lsrk'))
        assert required<=set(hashes),part
        trials=record['trials']
        assert trials and all(row.split('\t')[0]==part+'.lsrk' for row in trials)
        refused=sum(row.split('\t')[5]=='refused' for row in trials)
        assert refused==record['refused']==len(trials),part
        current[part]=refused
    return dict(current=current,historical=historical)
