"""Native mutation screen. Normal check uses full original bytes and three-arm fixtures."""
from pathlib import Path
import os, re, shutil, subprocess, tempfile
with tempfile.TemporaryDirectory() as tmp:
    root=Path(tmp)
    order=Path("order").read_text().split()
    from vendor import policy
    code=policy()+'\n'.join(Path(p).read_text() for p in order[:order.index('links.lsrk')+1])
    (root/'mac.lsrk').write_text(re.sub('^from .* import .*$', '', code, flags=re.M))
    for p in ('links.tsv','link_check.rs'):
        shutil.copyfile(Path('oracle')/p,root/p)
    subprocess.run([os.environ['LASER'],'build','mac.lsrk','--emit-abi','abi','--static-lib','libmac.a'],cwd=root,check=True)
    subprocess.run(['rustc','--edition=2021','link_check.rs','-Lnative=.','-lstatic=mac'],cwd=root,check=True)
    subprocess.run(['./link_check'],cwd=root,check=True)
