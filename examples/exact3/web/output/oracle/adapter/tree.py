import shutil
from pathlib import Path

def prepare(rust,work):
    tree=work/'reference'
    if not tree.exists():
        shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    return tree
