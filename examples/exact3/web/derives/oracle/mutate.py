"""Kmutate copies only the group. Borrow the frozen type declaration from the checkout."""
import os
from pathlib import Path
import shutil
import subprocess
import sys

root=Path(os.environ['DERIVES_ROOT'])
if len(sys.argv)>1:
    log=Path(os.environ['TMPDIR'])/'faults'
    log.mkdir(exist_ok=True)
    rows=[]
    for f in sorted(root.glob('*.lsrk')):
        target=log/(f.stem+'.tsv')
        result=subprocess.run(['kmutate',f.name,'--root','.','--run','python3 -B oracle/mutate.py',
                               '--out',target,'--max',sys.argv[1],'--seed','1'],cwd=root)
        if not target.exists():raise SystemExit(result.returncode or 1)
        rows.extend(target.read_text().splitlines()[int(bool(rows)):])
        Path('mutation-results.tsv').write_text('\n'.join(rows)+'\n')
else:
    shutil.copyfile(root.parent/'types.lsrk','types.lsrk')
    shutil.copyfile('vendor/base/006/text.lsrk','text.lsrk')
    lines=[line for f in sorted(root.glob('*.lsrk')) for line in Path(f.name).read_text().splitlines()]
    Path('trial.lsrk').write_text('\n'.join(sorted(lines,key=lambda x:not x.startswith('from ')))+'\n')
    subprocess.run([os.environ['LASER'],'build','trial.lsrk','--release','--lean','--target=wasm32','-o','trial.wasm'],check=True)
    subprocess.run(['node','oracle/wasm.mjs','trial.wasm'],check=True,timeout=15)
