"""A prior sweep reports its actual inputs, never the current compiler by default."""
import csv
import hashlib
import json
from pathlib import Path
from loan_replay import inputs

def digest(data):
    return hashlib.sha256(data).hexdigest()

def fingerprint(pin,files):
    h=hashlib.sha256((pin+'\0').encode())
    for path,value in sorted(files.items()):
        h.update((path+'\0').encode()+bytes.fromhex(value))
    return h.hexdigest()

def current():
    return {name:digest(Path(name).read_bytes()) for name in inputs()}

def read(name):
    with Path('oracle',name).open() as source:
        return list(csv.DictReader(source,delimiter='\t'))

def verify(pin):
    receipts=json.loads(Path('oracle/sweep-inputs.json').read_text())
    records=read('kmutate-pins.tsv')
    results=read('kmutate.tsv')
    assert [row['file'] for row in records]==Path('order').read_text().splitlines()
    assert {row['file'] for row in results}=={row['file'] for row in records}
    with Path('mutation-survivors.tsv').open() as source:
        survivors=list(csv.DictReader(source,delimiter='\t'))
    key=lambda r: tuple(r[k] for k in ('file','line','was','became'))
    assert all(r['reason'].strip() for r in survivors)
    assert sorted(key(r) for r in survivors)==sorted(key(r) for r in results if r['result']=='SURVIVED')
    assert all(r['result'] in ('refused','SURVIVED') for r in results)
    comparison={}
    for row in records:
        name=row['file']
        files=receipts[row['inputs_revision']]
        assert digest(Path(name).read_bytes())==files[name]==row['source_sha256'],name
        assert fingerprint(row['compiler_pin'],files)==row['inputs_sha256'],name
        sample=[r for r in results if r['file']==name]
        refused=sum(r['result']=='refused' for r in sample)
        assert refused==int(row['refused']) and 0<len(sample)<=40
        matches=False
        if name=='carrier.lsrk':
            assert files==current(),'changed carrier, dependency, replay, or vector'
            matches=row['compiler_pin']==pin
        comparison[name]=dict(pin=row['compiler_pin'],inputs_sha256=row['inputs_sha256'],
                              current=matches,sampled=len(sample),refused=refused,
                              equivalent=len(sample)-refused)
    return comparison

def manual(pin,program):
    paths=set(inputs())
    paths.update(['check.sh','oracle/run.py','oracle/receipts.py','oracle/snapshots.py',
                  'oracle/base.sha256','oracle/mutations.tsv','oracle/canvas-seeds.tsv'])
    paths.update(str(p) for p in Path('oracle').glob('*.lsrk'))
    files={p:digest(Path(p).read_bytes()) for p in sorted(paths)}
    files['assembled']=digest(program.encode())
    return fingerprint(pin,files)
