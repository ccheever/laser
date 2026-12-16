import os,sys,hashlib,subprocess,tempfile,json
from pathlib import Path

def prepare(group,stage):
    """Isolate the tests and inputs the sweep actually runs."""
    files={'names':['names.lsrk'],'checker':['checker.lsrk'],'walk':['names.lsrk','walk.lsrk'],'scrub':['scrub.lsrk'],'retention':['names.lsrk','retention.lsrk'],'fingerprint':['names.lsrk','walk.lsrk','fingerprint.lsrk']}[group]
    # Include sibling imports in the isolated source only when used.
    for p in files:
        code=Path(p).read_text()
        if p=='names.lsrk':
            code='\n'.join(l for l in code.splitlines() if not l.startswith('from "shared') and not l.startswith('from "digest'))+'\n'
        if p=='walk.lsrk': code='from "shared.lsrk" import CliWalk\nfrom "digest.lsrk" import base_sha256\n'+code
        if p=='scrub.lsrk': code='from "shared.lsrk" import CliBase\n'+code
        (stage/p).write_text(code)
    if group in ('names','retention','walk','fingerprint'):
        (stage/'text.lsrk').write_bytes(Path('vendor/base/text.lsrk').read_bytes())
    if group in ('walk','fingerprint'):
        (stage/'digest.lsrk').write_bytes(Path('vendor/base/digest.lsrk').read_bytes())
    if group in ('walk','fingerprint','scrub'):
        (stage/'shared.lsrk').write_bytes(Path('../shared.lsrk').read_bytes())
    order=[group+'.lsrk']+[p for p in files if p!=group+'.lsrk']
    if group=='fingerprint':order=['walk.lsrk','names.lsrk','fingerprint.lsrk']
    # Collect imports in front while leaving the mutated file intact.
    if group in ['walk','fingerprint','retention']:
        p=stage/'names.lsrk'
        (stage/'imports.txt').write_text(p.read_text().splitlines()[0]+'\n')
        p.write_text('\n'.join(p.read_text().splitlines()[1:])+'\n')
        order.insert(0,'imports.txt')
    (stage/'vectors.txt').write_text(replay(group))
    return 'cat '+' '.join(order)+' vectors.txt > trial.lsrk && "$LASER" test trial.lsrk --json'

def replay(group):
    if group=='names':
        from replay import names
        return names()
    if group=='checker':
        from replay import checker
        return checker()
    return Path('oracle/'+group+'.lsrk').read_text()

def sweep(group):
    path=Path('oracle/sweeps')
    path.mkdir(exist_ok=True)
    out=path/(group+'.tsv')
    cache=out.with_suffix('.json')
    with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as tmp:
        stage=Path(tmp)
        command=prepare(group,stage)
        digest=hashlib.sha256((command+os.environ['K_PIN']).encode())
        for p in sorted(stage.iterdir()):digest.update(p.read_bytes())
        digest.update(Path(__file__).read_bytes())
        key=digest.hexdigest()
        if not (cache.exists() and out.exists() and json.loads(cache.read_text())==[key,hashlib.sha256(out.read_bytes()).hexdigest()]):
            args=['kmutate',group+'.lsrk','--root',str(stage),'--max','40','--jobs',os.getenv('FW_JOBS','2'),'--run',command,'--out',str(out.resolve())]
            out.unlink(missing_ok=True)
            r=subprocess.run(args,cwd=stage)
            if r.returncode not in [0,1] or not out.exists(): raise RuntimeError(str(args))
            cache.write_text(json.dumps([key,hashlib.sha256(out.read_bytes()).hexdigest()])+'\n')
        import csv
        rows=list(csv.DictReader(out.open(),delimiter='\t'))
        assert rows and all(row['result'].lower() in ('refused','survived') for row in rows)
        return dict(group=group,hash=key,command=command,seeded=len(rows),refused=sum(row['result']=='refused' for row in rows))

if __name__=='__main__':
    for group in sys.argv[1:]: print(sweep(group),flush=True)
