"""Identify and validate the recorded K mutation experiments, never skip a test."""
import csv
import hashlib
import os
import sys
from pathlib import Path
from check import suites

root=Path("oracle/mutations")
def digest(name,cases,pin,mode):
    h=hashlib.sha256()
    vectors={'publication':['flags'],'image_sizes':['image'],'structure':['splice','change'],
             'order':['order'],'walk':['walk']}
    files=[Path('oracle')/(v+'.jsonl') for v in vectors.get(name,[])]
    files.extend(p for p in sorted(Path('vendor').rglob('*')) if p.is_file())
    for data in [name.encode(),pin.encode(),mode.encode(),Path(name+".lsrk").read_bytes(),
                 cases.encode(),*[p.read_bytes() for p in files]]:
        h.update(len(data).to_bytes(8,"little"))
        h.update(data)
    return h.hexdigest()

def verify(update=()):
    pins=root/"pins.tsv"
    active=os.environ["LASER_PIN"]
    with pins.open() as f:
        records={Path(row['file']).stem:row for row in csv.DictReader(f,delimiter='\t')}
    with Path('mutation-survivors.tsv').open() as f:
        equivalent={(r['file'],r['line'],r['was'],r['became']) for r in csv.DictReader(f,delimiter='\t') if r['reason']}
    seen=set()
    sampled=set()
    totals={}
    for name,body,cases,_ in suites():
        rec=records[name]
        if name in update:
            rec.update(compiler=active,wasm='dev')
        key=digest(name,cases,rec['compiler'],rec['wasm'])
        if name in update or ('--initial' in update and 'sha256' not in rec):
            rec.update(sha256=key)
        assert key==rec['sha256'],name
        source=Path(rec['file']).read_text().splitlines()
        with (root/(name+'.tsv')).open() as f:
            rows=list(csv.DictReader(f,delimiter='\t'))
        assert rows and name not in sampled
        sampled.add(name)
        for row in rows:
            assert row['file']==rec['file'] and row['source']==source[int(row['line'])-1].strip(),row
            result=row['result']
            if result=='SURVIVED':
                item=(row['file'],row['line'],row['was'],row['became'])
                assert item in equivalent,item
                seen.add(item)
            else:
                assert result=='refused',row
            totals[result]=totals.get(result,0)+1
    assert set(records)==sampled and seen==equivalent
    if update:
        with pins.open('w') as f:
            w=csv.DictWriter(f,fieldnames=['file','compiler','wasm','sha256'],delimiter='\t',lineterminator='\n')
            w.writeheader()
            w.writerows(records.values())
    print('Recorded Wasm samples by original pin',totals)
    return totals

if __name__=='__main__':
    verify(sys.argv[1:])
