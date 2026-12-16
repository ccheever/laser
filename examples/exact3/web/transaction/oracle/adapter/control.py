"""Run unmodified Rust on this host, with the same fixture settings."""
from pathlib import Path
import os, shutil, subprocess, tempfile

def workspace(root,tree):
    pin=os.environ['EXACT3_PIN']
    stamp=tree/'.reference'
    if stamp.is_file() and stamp.read_text()==pin:return
    # Publish only complete copies. An interrupted copy may already have
    # Cargo.toml and cannot be resumed over existing symlinks.
    with tempfile.TemporaryDirectory(dir=tree.parent) as scratch:
        fresh=Path(scratch)/'workspace'
        shutil.copytree(root,fresh,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
        (fresh/'.reference').write_text(pin)
        if tree.exists():tree.rename(Path(scratch)/'previous')
        fresh.rename(tree)

def control(root, target, work):
    tree=target/'transaction-stock'
    workspace(root,tree)
    (tree/'target').mkdir(exist_ok=True)
    temp=target/'t'
    temp.mkdir(exist_ok=True)
    adapter=Path(__file__).resolve().parent
    env=dict(os.environ,TMPDIR=str(temp),CARGO_NET_OFFLINE='true',
             NODE_OPTIONS='--require="'+str(adapter/'tempdir.cjs')+'"',
             CARGO_PROFILE_TEST_DEBUG='0',RUST_TEST_THREADS='2')
    for name in ['RUSTC_WRAPPER','RUSTDOCFLAGS','TX_LIB','TX_SKIP_ENTRY','TX_RECEIPTS']:
        env.pop(name,None)
    for label,package in [('routes','exact-web-routes-check'),('whole','exact-static-web')]:
        cmd=['cargo','test','--offline','--locked','--no-fail-fast','-p',package]
        path=work/('stock-'+label+'.log')
        with path.open('w') as log:
            proc=subprocess.run(cmd,env=env,cwd=tree,stdout=log,stderr=subprocess.STDOUT)
        yield label,cmd,proc.returncode,path

if __name__=='__main__':
    for label,cmd,code,path in control(*[Path(os.environ[k]).resolve() for k in ('RUST_TREE','CARGO_TARGET_DIR','TMPDIR')]):
        print(label,code,path,flush=True)
