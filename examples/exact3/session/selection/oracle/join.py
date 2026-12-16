"""Run the lead build on a private copy. Write no root indexes in the checkout."""
import os, shutil, subprocess, sys, tempfile
from pathlib import Path


def diagnostic():
    """Use the published renderers, with the default Wasm linker for arena loans."""
    sys.path.insert(0,str(Path('oracle').resolve()))
    import suite, index, runpy
    original=suite.cases

    def dispatch(name):
        if name not in ('selection','transport'):
            return original(name)
        cwd=Path.cwd()
        try:
            os.chdir(name)
            return runpy.run_path('oracle/render.py')['replay']()
        finally:
            os.chdir(cwd)

    suite.cases=dispatch
    groups=[name for name in index.plan() if Path(name,'sources.order').exists()
            or any(Path(name).glob('*.lsrk'))]
    native=suite.replay(groups,False)
    with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as tmp:
        dest=Path(tmp)
        report={}
        suite.assemble(groups,dest,report)
        source=(dest/'session.lsrk').read_text()
        tests=''.join('\n'+dispatch(name)+'\n' for name in groups)
        (dest/'suite.lsrk').write_text(source+tests)
        assert suite.hashlib.sha256((dest/'suite.lsrk').read_bytes()).hexdigest()==native['replay_sha256']
        subprocess.run([os.environ['LASER'],'build','suite.lsrk','--lean','--release',
                        '--target=wasm32','-o','suite.wasm'],cwd=dest,check=True)
        n=int(subprocess.check_output(['node','checks/oracle/wasm.js',dest/'suite.wasm']))
        print('Joined group Wasm tests',n,flush=True)
        assert n==native['group_passed']


if __name__=='__main__':
    session=Path('..').resolve()
    with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as tmp:
        root=Path(tmp)/'examples/exact3/session'
        shutil.copytree(session,root,symlinks=True)
        for p in session.parent.iterdir():
            if p!=session:
                (root.parent/p.name).symlink_to(p,target_is_directory=p.is_dir())
        os.environ['TMPDIR']=tmp
        os.environ['PYTHONDONTWRITEBYTECODE']='1'
        if sys.argv[1]=='registered':
            os.chdir(root)
            diagnostic()
        else:
            subprocess.run([sys.executable,'oracle/index.py',sys.argv[1]],cwd=root,check=True)
