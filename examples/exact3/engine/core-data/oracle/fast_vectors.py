"""Run only the edited file's fixed cases, stopping at the first Wasm failure."""
import os, re, shutil, subprocess, sys, tempfile
from pathlib import Path
from focus import focused, join, limited, replay

def subset(path):
    if path.name in ('transitions.lsrk','cancellations.lsrk'):
        return join([str(path),'oracle/'+path.name])
    code=join(join(['order','hosted']).split())
    vectors=limited(code)+join(['oracle/vectors.lsrk','oracle/schemas.lsrk'])+replay(Path('oracle/state.txt').read_text().splitlines())
    targets=set(re.findall(r'(?m)^(?:pub )?fn (\w+)',path.read_text()))
    return focused(code+vectors,targets)

if __name__=='__main__':
    source=subset(Path(sys.argv[1]))
    with tempfile.TemporaryDirectory() as d:
        root=Path(d)
        (root/'fast.lsrk').write_text(source)
        ld=shutil.which('wasm-ld')
        if ld:
            version=subprocess.check_output(['clang','-dumpversion'],text=True).split('.')[0]
            (root/('wasm-ld-'+version)).symlink_to(ld)
            os.environ['PATH']=d+os.pathsep+os.environ['PATH']
        subprocess.run([os.environ['LASER'],'build',root/'fast.lsrk','--target=wasm32','--release','--lean','-o',root/'fast.wasm'],check=True)
        n=int(subprocess.check_output(['node','oracle/wasm.js',root/'fast.wasm','all'],timeout=30))
        assert n==source.count('pub fn test_')>0
        print('fixed vectors passed',n)
