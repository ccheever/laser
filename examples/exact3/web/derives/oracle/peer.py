"""Build a copied seam against the actual published K dependency."""
from pathlib import Path
import os
import shutil
import subprocess
import sys
import tempfile

def trial(name):
    root=Path(os.environ['DERIVES_ROOT'])
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as d:
        work=Path(d)
        shutil.copyfile(root/'../shared/plan_view.lsrk',work/'plan_view.lsrk')
        src=Path(name+'.lsrk').read_text()
        if name=='resources':
            walk=(root/'../active/walk.lsrk').read_text()
            src=walk[walk.index('pub fn web_active_resource_inputs'):walk.index('@export_abi',walk.index('pub fn web_active_resource_inputs'))]+src
        if name=='visits':
            runtime=(root/'runtime.lsrk').read_text()
            src+='\n'+runtime[runtime.index('fn web_derives_put'):runtime.index('fn web_derives_span')]
        (work/'trial.lsrk').write_text(src)
        subprocess.run([os.environ['LASER'],'build',work/'trial.lsrk','--dev','--lean','--target=wasm32','-o',work/'trial.wasm'],check=True)
        subprocess.run(['node',root/'oracle/linked.mjs',work/'trial.wasm',name],check=True,timeout=30)

if __name__=='__main__':
    trial(sys.argv[1])
