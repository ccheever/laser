"""Add the lead's registration and callback providers to the group-only join."""
from pathlib import Path
import os
import shutil
import subprocess
import sys
import tempfile

root=Path.cwd().parent
sys.path.insert(0,str(root/'oracle'))
import group
from join import linked_source
from test_report import OPTIONS,validate

providers=[root/'shared'/name for name in ('registered.lsrk','callbacks.lsrk')]
shared=''.join(linked_source(p)+'\n' for p in providers)
tests=Path('oracle/registration_test.lsrk')
original=group.source

def source(directory):
    unit=original(directory)
    return shared+unit

def imports():
    work=Path(tempfile.mkdtemp(prefix='arrival-import.',dir=os.environ['CARGO_TARGET_DIR']))
    for p in [*providers,root/'shared/contracts/types.lsrk',root/'producer/sync.lsrk',Path('registration.lsrk'),tests]:
        shutil.copyfile(p,work/p.name)
    out=subprocess.check_output([os.environ['LASER'],'test',tests.name,*OPTIONS],cwd=work,text=True)
    assert validate(out,tests.name)==2
    subprocess.run([os.environ['LASER'],'build',tests.name,'--release','--lean','--target=wasm32','-o','tests.wasm'],cwd=work,check=True)
    assert int(subprocess.check_output(['node',root/'oracle/schedule/wasm.js'],cwd=work))==2

if __name__=='__main__':
    group.source=source
    if sys.argv[1]=='check':
        imports()
    group.main(sys.argv[1])
