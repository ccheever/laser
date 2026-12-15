import os, shutil, subprocess
from pathlib import Path

def stock(work,tree):
    dest=work/'integration'
    if not dest.exists():
        shutil.copytree(tree,dest,symlinks=True,ignore=lambda p,files:['target','.git'] if Path(p)==tree else [])
        subprocess.run(['git','init','-q'],cwd=dest,check=True)
        subprocess.run(['git','add','-f','.'],cwd=dest,check=True)
    for f in ['lean.rs','lean/components.rs','lean/sharing.rs']:
        path=Path('contract/cli/src')/f
        shutil.copyfile(tree/path,dest/path)
    return dest

cmd=['cargo','test','--offline','--locked','--no-fail-fast','-p','contract','-p','contract-difftest','--','--test-threads=2']
def suite(dest,log,extra=None):
    env=dict(os.environ,CARGO_TARGET_DIR=str(dest/'target'),CARGO_PROFILE_TEST_DEBUG='0')
    if extra: env.update(extra)
    with log.open('wb') as out:
        return subprocess.run(cmd,cwd=dest,env=env,stdout=out,stderr=subprocess.STDOUT).returncode

if __name__=='__main__':
    work=Path(os.environ['CARGO_TARGET_DIR'])/'proof'
    raise SystemExit(suite(stock(work,Path(os.environ['RUST_TREE'])),work/'stock.log'))
