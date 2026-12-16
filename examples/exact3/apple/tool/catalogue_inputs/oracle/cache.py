"""Keep the pin of each actual mutation measurement, including carried rows."""
import csv, hashlib, json, os, subprocess
from pathlib import Path
import mutate

index=Path('oracle/mutation-pins.json')
def signature(name):
    body=mutate.body(name)
    if name in ('batch','handoff','watch','payload','execution','host'):
        import join
        for path in join.providers():
            if path.name in body or path.name=='types.lsrk' or (name=='host' and path.name in ('diagnostic.lsrk','render.lsrk')):
                body+=path.read_text()
    if name in ('batch','handoff'): body+=Path('oracle/loans.rs').read_text()
    if name=='publish': body+=Path('oracle/receipts.rs').read_text()
    if name=='watch':
        body+=Path('oracle/watch_compare.rs').read_text()
    return hashlib.sha256(body.encode()).hexdigest()

def refresh(w,files,compiler,measured=()):
    old=json.loads(index.read_text()) if index.exists() else {}
    data=Path('oracle/mutations.tsv')
    records=list(csv.DictReader(data.open(),delimiter='\t')) if data.exists() else []
    run=[]
    for name in files:
        if name in measured: continue
        rows=[r for r in records if r['file']==name+'.lsrk']
        prior=old.get(name,{})
        if rows and prior.get('sha256')==signature(name) and prior.get('rows')==digest(rows):
            with (w/(name+'.tsv')).open('w') as out:
                write=csv.DictWriter(out,fieldnames=list(rows[0]),delimiter='\t',lineterminator='\n')
                write.writeheader()
                write.writerows(rows)
        else:
            run.append(name)
    if run:
        subprocess.run(['bash','oracle/sweep.sh',*run],check=True)
    for name in [*run,*measured]:
        rows=list(csv.DictReader((w/(name+'.tsv')).open(),delimiter='\t'))
        old[name]=dict(pin=compiler,sha256=signature(name),rows=digest(rows))
    return {name:old[name] for name in files}

def digest(rows):
    return hashlib.sha256(json.dumps(rows,sort_keys=True).encode()).hexdigest()
