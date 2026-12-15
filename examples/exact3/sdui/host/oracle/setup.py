import os, shutil
from pathlib import Path
work=Path(os.environ['TMPDIR'])
tree=Path(os.environ['RUST_TREE'])
def checkout(name):
    dst=work/name
    pin=os.environ['EXACT3_PIN']
    marker=work/(name+'.pin')
    if not marker.exists() or marker.read_text()!=pin:
        if dst.exists(): shutil.rmtree(dst)
        shutil.copytree(tree,dst,ignore=shutil.ignore_patterns('.git','target','node_modules'))
        marker.write_text(pin)
    host=dst/'sdui/host'
    shutil.rmtree(host)
    shutil.copytree(tree/'sdui/host',host)
    return host
