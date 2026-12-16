"""Keep the pin of each actual mutation measurement, including carried rows."""
import csv, hashlib, json, os, subprocess
from pathlib import Path
import mutate

index=Path('oracle/mutation-pins.json')
def signature(name):
    body=mutate.body(name)
    if name in ('batch','handoff','watch','payload','execution','host','storage','projection','queue'):
        import join
        for path in join.providers():
            # The archive writer includes only base_toml_write.
            # The diagnostic position helper belongs to lock decoding.
            if name=='host' and path.name=='position.lsrk': continue
            if path.name in body or path.name=='types.lsrk' or (name in ('host','projection') and path.name in ('diagnostic.lsrk','render.lsrk')):
                body+=path.read_text()
    if name in ('batch','handoff'): body+=Path('oracle/loans.rs').read_text()
    if name=='publish': body+=Path('oracle/receipts.rs').read_text()
    if name=='watch':
        body+=Path('oracle/watch_compare.rs').read_text()
    return hashlib.sha256(body.encode()).hexdigest()

def fingerprint(name,compiler):
    # Historical results are reported separately. A changed input cannot
    # replace a result from the compiler that actually measured it.
    files=sorted(Path('vendor/base').rglob('*.lsrk'))
    return digest([compiler,signature(name),[(str(f),hashlib.sha256(f.read_bytes()).hexdigest()) for f in files]])

def driver():
    return digest([(f,hashlib.sha256((Path("oracle")/f).read_bytes()).hexdigest())
                   for f in ('sweep.sh','mutate.py','join.py','replay.py','wasm.js','wasm-env.sh')])

def measurement(name,rows,compiler):
    assert 0<len(rows)<=40 and all(r['file']==name+'.lsrk' for r in rows)
    if name in ('archive','recipe'): assert len(rows)==40
    return dict(pin=compiler,sha256=signature(name),rows=digest(rows),
                key=fingerprint(name,compiler),driver=driver())

def refresh(w,files,compiler):
    pins=json.loads(index.read_text()) if index.exists() else {}
    data=Path('oracle/mutations.tsv')
    records=list(csv.DictReader(data.open(),delimiter='\t')) if data.exists() else []
    current=[]
    history=[]
    for name in files:
        prior=pins.get(name,{})
        rows=[r for r in records if r['file']==name+'.lsrk']
        if (not rows or prior.get('pin')!=compiler or prior.get('rows')!=digest(rows)
            or prior.get('sha256')!=signature(name) or prior.get('driver')!=driver()
            or prior.get('key')!=fingerprint(name,compiler)):
            current.append(name)
        else:
            history.extend(rows)
    if current:
        subprocess.run(['bash','oracle/sweep.sh',*current],check=True)
    live=[]
    for name in current:
        rows=list(csv.DictReader((w/(name+'.tsv')).open(),delimiter='\t'))
        pins[name]=measurement(name,rows,compiler)
        live.extend(rows)
    return current,pins,live,history

def digest(rows):
    return hashlib.sha256(json.dumps(rows,sort_keys=True).encode()).hexdigest()
