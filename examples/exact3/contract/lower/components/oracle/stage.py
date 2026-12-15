from pathlib import Path
import shutil, os
root=Path(__file__).resolve().parent
tree=Path(os.environ['RUST_TREE']).resolve()
work=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'lower_components'
def stage():
    ref=work/'workspace'
    for part,skip in [('', 'contract'),('contract','lower')]:
        p=ref/part
        p.mkdir(parents=True,exist_ok=True)
        for sub in (tree/part).iterdir():
            if sub.name in [skip,'.git','target']: continue
            dest=p/sub.name
            if dest.is_symlink() and dest.readlink()==sub: continue
            if dest.is_symlink(): dest.unlink()
            dest.symlink_to(sub)
    target=ref/'contract/lower'
    if target.exists(): shutil.rmtree(target)
    shutil.copytree(tree/'contract/lower',target,symlinks=True)
    return ref
if __name__=='__main__':
    src=stage()/'contract/lower/src'
    with (src/'components_tests.rs').open('ab') as out:
        out.write((root/'harvest.rs').read_bytes())
