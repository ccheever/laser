from pathlib import Path
import os, shutil

work = Path(os.environ['CARGO_TARGET_DIR']).resolve() / 'lower_design'
work.mkdir(exist_ok=True,parents=True)
os.environ['TMPDIR'] = str(work)
tree = Path(os.environ['RUST_TREE']).resolve() if os.environ.get('RUST_TREE') else None
overlay = work / 'overlay'
lower = overlay / 'contract/lower'
oracle = Path(__file__).resolve().parent

def stage():
    if tree is None: raise SystemExit('set RUST_TREE to the Exact3 checkout')
    # Mirror the workspace structure for relative paths, fixtures and build scripts.
    # The adapted pass also lends private scope frames from a local copy.
    if (overlay/'.source').exists() and (overlay/'.source').read_text()==str(tree):
        # Restore the reference types source before every fresh run.
        for path in ('contract/types/src/lib.rs','kernel/style/src/style/profiled.rs'):
            loan=overlay/path
            if not loan.is_symlink():
                loan.unlink(missing_ok=True)
                os.symlink(tree/path,loan)
        shutil.rmtree(lower,ignore_errors=True)
        shutil.copytree(tree/'contract/lower',lower,symlinks=True)
        examples()
        return
    if overlay.exists():
        shutil.rmtree(overlay)
    def copy(src,dst):
        if Path(src).is_relative_to(tree/'contract/lower'):
            return shutil.copy2(src,dst)
        os.symlink(src,dst)
    shutil.copytree(tree,overlay,symlinks=True,copy_function=copy,
                    ignore=shutil.ignore_patterns('.git','target'))
    (overlay/'.source').write_text(str(tree))
    examples()

def examples():
    (lower/'examples').mkdir(exist_ok=True)
    shutil.copyfile(oracle/'harvest.rs', lower/'examples/design_harvest.rs')

if __name__=='__main__':
    stage()
