"""File-specific fast checks and content-addressed mutation results."""
import csv,hashlib,json,os,shutil,subprocess,sys,tempfile
from pathlib import Path
from assembly import assemble
from stage import stage_process

def script(name):
    common=Path('oracle/wasm.js').read_text().split('function compare(')[0]
    return common+Path('oracle',name+'.js').read_text()

def run(name,wasm):
    subprocess.run(['node','-',wasm],input=script(name),text=True,check=True,timeout=60)

def pins(name):
    paths=[Path(p) for p in Path('order').read_text().splitlines()]
    paths=paths[:paths.index(Path(name+'.lsrk'))+1] if name!='products' else [Path(p) for p in Path('oracle/sweep/order').read_text().splitlines()]+[Path('products.lsrk')]
    paths+=sorted(Path('vendor').rglob('*.lsrk'))
    paths+=[Path('oracle',k) for k in ['change.py','assembly.py','stage.py','wasm.js',name+'.js',name+'.jsonl']]
    return dict(compiler=subprocess.check_output([os.environ['LASER'],'--version'],text=True).strip(),
        hashes={str(p):hashlib.sha256(p.read_bytes()).hexdigest() for p in paths})

def sweep(name):
    out=Path(os.environ['CARGO_TARGET_DIR'])/'artifacts'/(name+'.tsv')
    fast='python3 -B oracle/change.py fast '+name
    full='python3 -B oracle/change.py extended '+name
    cmd=['kmutate',name+'.lsrk','--root','.','--max','40','--jobs','2','--fast',fast,'--run',full,'--out',str(out)]
    inputs=pins(name)
    result=subprocess.run(cmd)
    assert inputs==pins(name)
    assert out.exists() and result.returncode in (0,1)
    out.with_suffix('.json').write_text(json.dumps(dict(inputs=inputs,command=cmd[:-2]),indent=2)+'\n')

def check(name,extended):
    with tempfile.TemporaryDirectory() as tmp:
        work=Path(tmp)
        stage_process(work)
        for f in Path('vendor/base').glob('*.lsrk'): shutil.copy(f,work)
        (work/'artifacts.lsrk').write_text(assemble())
        wasm=work/'check.wasm'
        subprocess.run([os.environ['LASER'],'build','artifacts.lsrk','--target=wasm32','--lean','--release' if extended else '--dev','-o',wasm],cwd=work,check=True,stdout=subprocess.DEVNULL)
        run(name,wasm)
        if extended:
            subprocess.run(['node','oracle/wasm.js',wasm],check=True,timeout=60)

if __name__=='__main__':
    mode,name=sys.argv[1:]
    if mode=='sweep': sweep(name)
    elif mode=='live': run(name,Path(os.environ['CARGO_TARGET_DIR'])/'artifacts/art.wasm')
    else: check(name,mode=='extended')
