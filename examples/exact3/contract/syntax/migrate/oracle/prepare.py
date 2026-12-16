from pathlib import Path
import os,shutil
tree=Path(os.environ['RUST_TREE'])
target=Path(os.environ['CARGO_TARGET_DIR']).resolve()
def ignore(parent, names):
    return {n for n in names if n in {'.git','target'} or (Path(parent)/n).resolve()==target}
shutil.copytree(tree,'work',symlinks=True,ignore=ignore)
