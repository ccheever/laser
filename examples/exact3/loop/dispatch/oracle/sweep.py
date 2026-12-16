"""Audit each implementation against the checked-in Rust vectors."""
import hashlib,json,os,subprocess,sys,tempfile
from pathlib import Path
import check as c

def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def fingerprint():
    paths=[Path(x) for x in c.order]+[Path('oracle')/x for x in ('sweep.py','wasm.js','vectors.jsonl')]
    paths+=list(Path('vendor/base').glob('*.lsrk'))+[Path('../types.lsrk'),Path('../shared/unit_catalog.lsrk')]
    return dict(inputs={str(p):digest(p) for p in paths},compiler=c.run([c.laser,'--version']).strip())

def verify():
    result=json.loads(Path('oracle/audit.json').read_text())
    assert result['fingerprint']==fingerprint()
    assert set(result['sweeps'])==set(c.order)
    for name,info in result['sweeps'].items():
        assert info['sha256']==digest(Path('oracle')/(name+'.tsv'))
    return result['sweeps']

def fast():
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as folder:
        c.work=Path(folder)
        c.stage()
        c.run([c.laser,'build','dispatch.lsrk','--release','--lean','--target=wasm32','-o','dispatch.wasm','--json'])
        count=int(c.run(['node',c.root/'oracle/wasm.js','dispatch.wasm',c.vectors]))
        assert count==len(c.vectors.read_text().splitlines())

def sweep():
    info=fingerprint()
    results={}
    command='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/sweep.py fast'
    env=dict(os.environ,LO_PARENT=str(c.root.parent))
    for name in c.order:
        out=Path('oracle')/(name+'.tsv')
        cmd=['kmutate',name,'--root','.','--run',command,'--max','8','--jobs','1','--out',str(out)]
        p=subprocess.run(cmd,env=env)
        assert out.exists() and p.returncode in (0,1)
        rows=out.read_text()
        results[name]=dict(refused=rows.count('\trefused\t'),survived=rows.count('\tSURVIVED\t'),sha256=digest(out))
        print(name,results[name],flush=True)
    assert info==fingerprint()
    Path('oracle/audit.json').write_text(json.dumps(dict(fingerprint=info,sweeps=results),indent=2)+'\n')

if __name__=='__main__':
    if sys.argv[1:] == ['fast']: fast()
    else: sweep()
