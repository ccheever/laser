import csv,hashlib,json,os,subprocess,sys
from pathlib import Path
folder=Path('oracle/sweeps')

def digest(file):
    h=hashlib.sha256(os.environ['K_PIN'].encode())
    paths=[Path('order'),*(Path(n) for n in Path('order').read_text().splitlines()),
           *Path('vendor/base').glob('*.lsrk'),Path('oracle/wasm.js'),Path('oracle/wasm.py'),
           Path('oracle/common.py'),Path('oracle/stage.py'),Path('oracle/replay.py'),
           Path('oracle/sweep.py')]
    from wasm import vectors
    h.update(vectors(file).encode())
    paths+=[Path('oracle/'+n) for n in ['rank.jsonl','args.json','measurements.json','traces.json','responses.json']]
    for p in sorted(paths):
        h.update(str(p).encode()+b'\0'+p.read_bytes())
    return h.hexdigest()

def sweep(file):
    cmd=['kmutate',file+'.lsrk','--root','.','--run','python3 -B oracle/wasm.py '+file,
         '--max','40','--jobs','2','--timeout','45','--seed','73','--out',str(folder/(file+'.tsv'))]
    print(' '.join(cmd),flush=True)
    result=subprocess.run(cmd)
    if result.returncode not in (0,1): raise RuntimeError(cmd)
    tsv=(folder/(file+'.tsv'))
    rows=list(csv.DictReader(tsv.open(),delimiter='\t'))
    assert rows and all(r['result'] in ('SURVIVED','refused') for r in rows)
    (folder/(file+'.json')).write_text(json.dumps(dict(command=cmd,digest=digest(file),
        trials=len(rows),survivors=sum(r['result']=='SURVIVED' for r in rows),
        results=hashlib.sha256(tsv.read_bytes()).hexdigest()),indent=2)+'\n')
if __name__=='__main__':
    for file in sys.argv[1:]: sweep(file)
