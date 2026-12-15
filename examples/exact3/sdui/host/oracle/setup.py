import os, shutil
from pathlib import Path
work=Path(os.environ['TMPDIR'])
tree=Path(os.environ['RUST_TREE'])
def checkout(name):
    dst=work/name
    if not dst.exists():
        shutil.copytree(tree,dst,ignore=shutil.ignore_patterns('.git','target','node_modules'))
    host=dst/'sdui/host'
    shutil.rmtree(host)
    shutil.copytree(tree/'sdui/host',host)
    return host
