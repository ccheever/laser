"""Replay committed vectors in the temporary tree supplied by kmutate."""
import csv, fcntl, gzip, hashlib, json, os, subprocess, sys
from pathlib import Path

RUN='if [ -n "${CA_SHELL_ENV:-}" ]; then . "$CA_SHELL_ENV" || exit 1; fi; python3 oracle/audit.py'

def check_copy():
    out=Path(os.environ['S'])/'audit'
    out.mkdir(exist_ok=True)
    env=dict(os.environ,S=str(out))
    (out/'vectors').write_bytes(gzip.decompress(Path('oracle/vectors.gz').read_bytes()))
    subprocess.run([sys.executable,'oracle/replay.py','k'],env=env,check=True)
    module='wide' if env['CA_FILE']=='bulk.lsrk' else 'collection'
    p=out/(module+'.lsrk')
    # The unmodified baseline recurs for each implementation file. Reuse
    # only a successful build of exactly those bytes on the same pin.
    if Path('oracle/audit.lsrk').exists():
        with p.open('ab') as target:
            target.write(b'\n'+Path('oracle/audit.lsrk').read_bytes())
            target.write(b'\n'+Path('oracle/witness.lsrk').read_bytes())
            # The three-arm owner suite runs the union of these tests.
            guard=Path('oracle/guards')/env['CA_FILE']
            if guard.exists():
                target.write(b'\n'+guard.read_bytes())
    digest=hashlib.sha256(p.read_bytes()+env['CA_PIN'].encode()+Path(env['LASER']).read_bytes()).hexdigest()
    wasm=out/(digest+'.wasm')
    log=out/(digest+'.log')
    with log.open('w') as stream:
        if not wasm.exists():
            subprocess.run([env['LASER'],'build',p,'--target=wasm32','--wasm-ld-arg=-zstack-size=524288','--release','--lean','-o',wasm],
                           env=env,stdout=stream,stderr=subprocess.STDOUT,check=True)
        subprocess.run(['node','oracle/wasm.js',wasm.name],env=env,stdout=stream,stderr=subprocess.STDOUT,check=True)

def classify(name,row):
    if row['result']!='SURVIVED': return row
    with open('mutation-survivors.tsv') as table:
        for record in csv.DictReader(table,delimiter='\t'):
            if record['file']==name and all(record[k]==row[k] for k in ('line','was','became')):
                assert record['reason'] and row['source'].strip()==record['source']
                return dict(row,result='equivalent',reason=record['reason'])
    return row

def sweep():
    out=Path(os.environ['S'])/'audit'
    out.mkdir(exist_ok=True)
    digest=hashlib.sha256(os.environ['CA_PIN'].encode()+Path(os.environ['LASER']).read_bytes())
    for file in sorted([*Path('.').rglob('*.lsrk'),Path('oracle/order'),Path('oracle/vectors.gz'),Path('mutation-survivors.tsv'),
                        Path('oracle/replay.py'),Path('oracle/wasm.js'),Path(__file__)]):
        digest.update(file.read_bytes())
    stamp=out/'summary.json'
    if '--resume' in sys.argv and stamp.exists():
        saved=json.loads(stamp.read_text())
        if saved['inputs']==digest.hexdigest():
            print('Reusing successful per-file audit of identical inputs')
            return
    selected=[x for x in sys.argv[1:] if x!='--resume']
    results={}
    # Exercise streaming inputs first so lease and early-stop findings
    # surface without waiting for unrelated modules to build.
    order=lambda p:(p.stem not in ('forward','source'),p.name)
    for path in sorted(Path('.').glob('*.lsrk'),key=order):
        if path.stem.endswith('_tests'):continue
        if selected and path.name not in selected:continue
        print(path.name,flush=True)
        env=dict(os.environ,CA_FILE=path.name)
        command=['kmutate',path.name,'--root','.','--run',RUN,
                 '--max','2','--seed','1','--jobs','1','--timeout','600','--out',str(out/(path.stem+'.tsv'))]
        p=subprocess.run(command,env=env,capture_output=True,text=True)
        log=p.stdout+p.stderr
        (out/(path.stem+'.txt')).write_text(log)
        print(log[-600:],flush=True)
        if p.returncode and 'SURVIVED' not in log: p.check_returncode()
        with (out/(path.stem+'.tsv')).open() as report:
            rows=list(csv.DictReader(report,delimiter='\t'))
        assert len(rows)==2 or (not rows and '0 possible faults' in log)
        results[path.name]=[{k:v for k,v in classify(path.name,r).items() if k not in ('file','seconds','source')} for r in rows]
    assert results
    failures=[name for name,rows in results.items() if any(r['result'] not in ('refused','equivalent') for r in rows)]
    assert not failures,failures
    if not selected:
        stamp.write_text(json.dumps(dict(inputs=digest.hexdigest(),results=results,seed=1,max_per_file=2)))

if __name__=='__main__':
    if 'KMUTATE_ROOT' in os.environ: check_copy()
    else:
        # A standalone audit and the full check can share a target.
        with (Path(os.environ['S'])/'audit.lock').open('a') as lock:
            fcntl.flock(lock,fcntl.LOCK_EX)
            sweep()
