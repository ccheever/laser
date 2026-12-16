import os, shutil, subprocess
from pathlib import Path
work = Path(os.environ['CAP'])
tree = work/'exact3'
tool = tree/'apple/tool'
original = Path(os.environ.get('RUST_TREE','.')).resolve()

def prepare():
    assert (original/'apple/tool/Cargo.toml').exists()
    assert tree.resolve() != original and tree not in original.parents
    marker=work/'.private'
    if tree.exists():
        assert marker.exists() and not tree.is_symlink()
        shutil.rmtree(tree)
    marker.touch()
    def ignore(folder,names):
        if Path(folder)!=original: return set()
        return {'.git','target'} | {p for p in names if (original/p) in work.parents}
    shutil.copytree(original,tree,symlinks=True,ignore=ignore)
    subprocess.run(['git','init','-q'],cwd=tree,check=True)

if __name__=='__main__': prepare()
