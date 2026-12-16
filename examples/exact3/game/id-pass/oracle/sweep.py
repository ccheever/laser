"""Keep historical pins, verify the inputs and verdicts of the new focused sweep."""
import csv
import hashlib
import json
import os
from pathlib import Path
import sys

table=Path('oracle/kmutate.tsv')
manifest=Path('oracle/sweep.json')

def rows(path):
    with path.open(newline='') as f:
        return list(csv.DictReader(f,delimiter='\t'))

def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def summary(file,pin):
    inputs={Path(p) for p in Path('modules').read_text().split()}
    inputs.update(p for p in Path('vendor').rglob('*') if p.is_file())
    inputs.update(map(Path,['modules','check.sh','oracle/check.py','oracle/audit_k.py',
                            'oracle/replay.lsrk','oracle/private.lsrk','oracle/vectors.txt',
                            'oracle/mutations.tsv','mutation-survivors.tsv',table]))
    data=rows(table)
    scoped=[r for r in data if r['file']==file]
    assert len(scoped)==40 and all(r['compiler']==pin for r in scoped)
    assert all(r['result'] in ('refused','SURVIVED') and r['compiler'] for r in data)
    def key(r): return tuple(r[k] for k in ('file','line','was','became'))
    reasons=rows(Path('mutation-survivors.tsv'))
    assert all(r['reason'].strip() for r in reasons)
    open_cases={key(r) for r in data if r['result']=='SURVIVED'}
    assert open_cases=={key(r) for r in reasons},open_cases.symmetric_difference(map(key,reasons))
    return dict(file=file,compiler=pin,fast='K_FOCUS=1 ./check.sh mutant',run='./check.sh mutant',
                max_faults=40,jobs=2,refused=sum(r['result']=='refused' for r in scoped),
                historical_rows=len(data)-len(scoped),sha256={str(p):digest(p) for p in sorted(inputs)})

def verify(pin):
    saved=json.loads(manifest.read_text())
    actual=summary(saved['file'],pin)
    assert actual==saved,('sweep inputs changed',sorted(k for k,v in actual['sha256'].items()
                                                         if saved['sha256'].get(k)!=v))
    return dict(file=saved['file'],refused=saved['refused'],manifest_sha256=digest(manifest))

if __name__=='__main__':
    pin=os.environ['K_PIN']
    new=rows(Path(sys.argv[1]))
    file,={r['file'] for r in new}
    old=rows(table)
    combined=[r for r in old if r['file']!=file]+[dict(r,compiler=pin) for r in new]
    with table.open('w',newline='') as f:
        writer=csv.DictWriter(f,fieldnames=list(old[0]),delimiter='\t',lineterminator='\n')
        writer.writeheader()
        writer.writerows(combined)
    manifest.write_text(json.dumps(summary(file,pin),indent=2)+'\n')
    print(verify(pin))
