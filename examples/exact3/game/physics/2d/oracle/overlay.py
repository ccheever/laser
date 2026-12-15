"""Build isolated sibling crates without writing into the reference."""
from pathlib import Path
import os,shutil
s=Path(os.environ['S'])
game=Path(os.environ['RUST_TREE'])/'game'

def copy_source(name):
    ws=s/name
    base=ws/'physics/2d'
    if base.exists():shutil.rmtree(base)
    shutil.copytree(game/'physics/2d',base)
    for dep in ('core','sources'):
        dst=base.parent/dep
        if not dst.exists():dst.symlink_to(game/'physics'/dep,target_is_directory=True)
    return base/'src'

def add(path,text):
    with path.open('a') as f:f.write('\n'+text+'\n')
