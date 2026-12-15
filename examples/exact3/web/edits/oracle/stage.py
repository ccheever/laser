from pathlib import Path
import os,shutil,sys

src=Path(__file__).resolve().parent
def stage(tree,work,adapter=False,stock=False):
    dest=work/('stock' if stock else 'linked' if adapter else 'reference')
    dest.mkdir(exist_ok=True)
    for p in tree.iterdir():
        if p.name in ('web','target','.git'):continue
        d=dest/p.name
        if not d.is_symlink():
            d.symlink_to(p,target_is_directory=p.is_dir())
    shutil.copytree(tree/'web',dest/'web',symlinks=True,dirs_exist_ok=True)
    # generate::root() writes comparison products into the workspace target
    # even when Cargo uses a separate build directory.
    (dest/'target').mkdir(exist_ok=True)
    if stock:
        return dest
    web=dest/'web/src'
    if adapter:
        (web/'paint_edit/omission.rs').unlink()
        (web/'lib.rs').touch()
        for f in (src/'adapter').glob('*.rs'):
            shutil.copyfile(f,web/f.name)
    else:
        shutil.copyfile(src/'adapter/paint_loan.rs',web/'paint_edit/paint_loan.rs')
        shutil.copyfile(src/'capture.rs',web/'paint_edit/capture.rs')
        with (web/'paint_edit.rs').open('a') as f:
            f.write('\n#[cfg(test)] mod capture;\n')
    return dest
if __name__=='__main__':
    print(stage(Path(os.environ['RUST_TREE']).resolve(),Path(os.environ['CARGO_TARGET_DIR'])/'web-edits',len(sys.argv)>1))
