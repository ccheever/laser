import os, shutil, subprocess
from pathlib import Path
from adapter.install import install
from suite import suite

def integrated(tree,work):
    root=work/'integrated'
    control=work/'indexed'
    if not root.exists():
        if os.uname().sysname=='Darwin' and not (tree/'.git').exists():
            subprocess.run(['cp','-cR',tree,root],check=True)
        else:
            shutil.copytree(tree,root,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    if not (root/'.git/index').exists():
        subprocess.run(['git','init','-q'],cwd=root,check=True)
        (root/'.git/objects/info/alternates').write_text(str(control/'.git/objects')+'\n')
        shutil.copyfile(control/'.git/index',root/'.git/index')
    for f in ['build.rs','src/hourly/artifacts.rs','src/hourly/artifacts/evidence.rs','src/hourly/artifacts/workspaces.rs']:
        shutil.copyfile(tree/'loop'/f,root/'loop'/f)
    install(root,work)
    tests=Path('coverage.csv').read_text().splitlines()[1:]
    for row in tests:
        path,_,kind,*_=row.split(',')
        if kind=='test':
            assert (root/path).read_bytes()==(tree/path).read_bytes()
    import time
    stock=work/"stock.log"
    while stock.exists() and "running 51 tests" not in stock.read_text() and "error:" not in stock.read_text():
        time.sleep(5)
    return suite(root,work,'adapted')

if __name__=='__main__':
    print(integrated(Path(os.environ['RUST_TREE']),Path(os.environ['CARGO_TARGET_DIR'])/'artifacts'))
