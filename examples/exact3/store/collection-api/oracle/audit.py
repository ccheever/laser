"""Replay committed vectors in the temporary tree supplied by kmutate."""
import gzip, hashlib, os, subprocess, sys
from pathlib import Path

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
    digest=hashlib.sha256(p.read_bytes()+env['CA_PIN'].encode()+Path(env['LASER']).read_bytes()).hexdigest()
    wasm=out/(digest+'.wasm')
    log=out/(digest+'.log')
    with log.open('w') as stream:
        if not wasm.exists():
            subprocess.run([env['LASER'],'build',p,'--target=wasm32','--wasm-ld-arg=-zstack-size=524288','--release','--lean','-o',wasm],
                           env=env,stdout=stream,stderr=subprocess.STDOUT,check=True)
        subprocess.run(['node','oracle/wasm.js',wasm.name],env=env,stdout=stream,stderr=subprocess.STDOUT,check=True)

def sweep():
    out=Path(os.environ['S'])/'audit'
    out.mkdir(exist_ok=True)
    for path in sorted(Path('.').glob('*.lsrk')):
        if path.stem.endswith('_tests'):continue
        if len(sys.argv)>1 and path.name not in sys.argv[1:]:continue
        print(path.name,flush=True)
        env=dict(os.environ,CA_FILE=path.name)
        command=['kmutate',path.name,'--root','.','--run','python3 oracle/audit.py',
                 '--max','1','--seed','1','--jobs','1','--timeout','600','--out',str(out/(path.stem+'.tsv'))]
        p=subprocess.run(command,env=env,capture_output=True,text=True)
        log=p.stdout+p.stderr
        (out/(path.stem+'.txt')).write_text(log)
        print(log[-600:],flush=True)
        if p.returncode and 'SURVIVED' not in log: p.check_returncode()

if __name__=='__main__':
    if 'KMUTATE_ROOT' in os.environ: check_copy()
    else: sweep()
