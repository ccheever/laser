import csv,hashlib,json,os,subprocess,sys
from pathlib import Path
folder=Path('oracle/sweeps')

def sha(data):
    return hashlib.sha256(data).hexdigest()

def target(file):
    return 'oracle/historical.lsrk' if file=='historical' else file+'.lsrk'

def inputs(file):
    from wasm import vectors
    return dict(source=sha(Path(target(file)).read_bytes()),vectors=sha(vectors(file).encode()))

def digest(file,pin):
    paths=[*Path('vendor').rglob('*.lsrk'),*(Path('oracle',p) for p in
           ('wasm.js','wasm.py','common.py','stage.py','replay.py','sweep.py'))]
    # Only the transitive K inputs of this replay affect its fingerprint.
    import re
    sources={p:Path(p).read_text() for p in Path('order').read_text().splitlines()}
    if file=="historical": sources[target(file)]=Path(target(file)).read_text()
    names={name:p for p,src in sources.items() for name in re.findall(r'(?:fn|const) (\w+)',src)}
    pending=[target(file)]
    checked=set()
    while pending:
        p=pending.pop()
        if p in checked: continue
        checked.add(p)
        pending.extend(names[n] for n in re.findall(r'\b(?:lo_cli_|LO_CLI_)\w+',sources[p]) if n in names)
    paths.extend(Path(p) for p in checked)
    h=hashlib.sha256(pin.encode()+json.dumps(inputs(file),sort_keys=True).encode())
    for p in sorted(paths): h.update(str(p).encode()+b'\0'+p.read_bytes())
    return h.hexdigest()

def current(file,meta):
    record=json.loads(meta.read_text())
    prior=json.loads((folder/'prior.json').read_text())
    # Staging now includes the independent shared unit catalog. Retain
    # earlier sweeps only with their recorded inputs and a current hash
    # of the replay driver and all reachable fragments.
    saved=json.loads((folder/'before-catalog.json').read_text()).get(file)
    if saved and saved['record']==sha(meta.read_bytes()):
        return saved['digest']==digest(file,record.get('pin',prior['pin']))
    return 'pin' in record and record['digest']==digest(file,record['pin'])

def sweep(file):
    cmd=['kmutate',target(file),'--root','.','--fast','python3 -B oracle/wasm.py '+file,
         '--run','bash check.sh fault',
         '--max','40','--jobs','2','--timeout','45','--seed','73','--out',str(folder/(file+'.tsv'))]
    print(' '.join(cmd),flush=True)
    result=subprocess.run(cmd)
    if result.returncode not in (0,1): raise RuntimeError(cmd)
    tsv=(folder/(file+'.tsv'))
    rows=list(csv.DictReader(tsv.open(),delimiter='\t'))
    assert rows and all(r['result'] in ('SURVIVED','refused') for r in rows)
    (folder/(file+'.json')).write_text(json.dumps(dict(command=cmd,pin=os.environ['K_PIN'],digest=digest(file,os.environ['K_PIN']),
        trials=len(rows),survivors=sum(r['result']=='SURVIVED' for r in rows),
        results=hashlib.sha256(tsv.read_bytes()).hexdigest()),indent=2)+'\n')
if __name__=='__main__':
    for file in sys.argv[1:]: sweep(file)
