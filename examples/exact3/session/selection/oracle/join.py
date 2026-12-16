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
    native=None if sys.argv[1]=='wasm' else suite.replay(groups,False)
    cases={name:dispatch(name) for name in groups}
    count=0
    # Arena loans require the default linker, but the archive tests alone
    # need the larger stack. Keep all tests and both sets of assertions.
    for archive in (False,True):
        with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as tmp:
            dest=Path(tmp)
            if archive:
                cwd=Path.cwd()
                try:
                    os.chdir('archive')
                    source=runpy.run_path('oracle/assembly.py')['join']()
                finally:
                    os.chdir(cwd)
            else:
                suite.assemble(groups,dest,{})
                source=(dest/'session.lsrk').read_text()
            tests=''.join('\n'+text+'\n' for name,text in cases.items() if (name=='archive')==archive)
            (dest/'suite.lsrk').write_text(source+tests)
            flags=['--wasm-ld-arg','-zstack-size=1048576'] if archive else []
            subprocess.run([os.environ['LASER'],'build','suite.lsrk','--lean','--release',
                            '--target=wasm32',*flags,'-o','suite.wasm'],cwd=dest,check=True)
            n=int(subprocess.check_output(['node','archive/oracle/wasm.js' if archive else 'checks/oracle/wasm.js',dest/'suite.wasm']))
            print('Archive' if archive else 'All groups except archive','Wasm tests',n,flush=True)
            assert n==tests.count('pub fn test_')>0
            count+=n
    if native: assert count==native['group_passed']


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
        if sys.argv[1] in ('registered','wasm'):
            os.chdir(root)
            diagnostic()
        else:
            subprocess.run([sys.executable,'oracle/index.py',sys.argv[1]],cwd=root,check=True)
