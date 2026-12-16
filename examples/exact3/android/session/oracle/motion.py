"""Use the motion lane's join, declaration extraction and adapter unchanged."""
from pathlib import Path
import os,sys,shutil,re,hashlib

def restore(tree,rust):
    shutil.copytree(rust/'motion/src',tree/'motion/src',dirs_exist_ok=True,copy_function=shutil.copy2)

def build(run,work,tree):
    root=Path.cwd()
    os.chdir('vendor/motion')
    sys.path.insert(0,str(Path('oracle').resolve()))
    d=work/'motion'
    abi=d/'abi'
    abi.mkdir(exist_ok=True,parents=True)
    try:
        from groups import inputs
        from schemas import separate
        from fixtures import declarations
        files=inputs()
        def source(names):return '\n'.join(files[n].read_text() for n in names)+'\n'
        text,imports=separate(source(files),d)
        (d/'motion.lsrk').write_text(text)
        run(os.environ['LASER'],'build',d/'motion.lsrk','--lean','--release','--emit-abi',abi,'--static-lib',abi/'libmotion.a')
        if tree is None:return
        run('rustc','-O','--edition=2021','--crate-name','laser_motion','--crate-type','rlib',abi/'motion.rs','-Lnative='+str(abi),'-lstatic=motion','--out-dir',abi)
        # The upstream script is a CLI that unconditionally runs the whole
        # suite. Load only its module map and adapter materialization steps.
        script=Path('oracle/check.py').read_text()
        names=script[script.index('entries = ['):script.index('libm = [')]
        methods=script[script.index('def link_adapter'):script.index('def cross_checks')]
        install=script[script.index('def integrate()'):script.index('    flags=f"-Ldependency=',script.index('def integrate()'))]
        report={'rung3':{},'rung1':{'module_sha256':[p.name for p in d.glob('*.lsrk')]}}
        context=dict(re=re,Path=Path,workspace=lambda _:tree,source=source,oracle=Path('oracle'),
                     adapt=Path('oracle/adapter'),call=run,d=d,abi=abi,declarations=declarations,report=report)
        exec(names+methods+install,context)
        context['integrate']()
        digest=hashlib.sha256((abi/'liblaser_motion.rlib').read_bytes()).hexdigest()
        with (tree/'motion/src/lib.rs').open('a') as f:f.write('\n// ABI '+digest+'\n')
        os.environ['MOTION_ABI']=str(abi)
        os.environ['RUSTC_WORKSPACE_WRAPPER']=str(root/'oracle/motion_rustc.py')
        return dict(sources=len(files),modules=len(context['entries'])+1,imports=len(imports))
    finally:
        sys.path.pop(0)
        os.chdir(root)
