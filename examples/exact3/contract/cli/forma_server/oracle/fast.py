import os, shutil, sys, subprocess, tempfile
from pathlib import Path
from check import replay
def wasm(work,src,tests,run):
    (work/'replay.lsrk').write_text(src+'\n'+tests.replace('pub fn test_','@export_abi\npub fn test_'))
    run(1,os.environ['LASER'],'build','replay.lsrk','--release','--lean','--target=wasm32')
    count=tests.count('pub fn test_')
    print(run(2,'node',Path('oracle/wasm.mjs').resolve(),str(count)))
    return count
if __name__=='__main__':
    with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as d:
        work=Path(d)
        for p in Path('vendor/base').glob('*.lsrk'): shutil.copy(p,work)
        src='\n'.join(Path(p).read_text() for p in ['imports']+Path('order').read_text().split())
        tests=replay(Path('oracle/vectors.txt').read_text())+Path('oracle/misuse.lsrk').read_text()
        def run(rung,*cmd):
            return subprocess.check_output(cmd,cwd=d,text=True)
        wasm(work,src,tests,run)
