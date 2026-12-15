"""One checked Pilot replay per mutated source. Run from the copy kmutate made."""
from pathlib import Path
import os, subprocess, sys, tempfile

root=Path.cwd()
sys.path.insert(0,str(root))
from join import join, modules
file=Path(sys.argv[1]).stem
names=[name for name,parts in modules.items() if file in parts.split()]
production=file=='authority'
if production:
    names=['delivery']
assert names,file
parts=list(dict.fromkeys(p for name in names for p in modules[name].split()))
if production:
    parts[parts.index('oracle/linked')]='authority'
    parts.append('oracle/production_test')
if 'page' in names:
    parts.append('oracle/refusal')
for n in names:
    if Path('oracle/private_'+n+'.lsrk').exists(): parts.append('oracle/private_'+n)
with tempfile.TemporaryDirectory() as work:
    k=Path(work)/'probe.lsrk'
    k.write_text(join(' '.join(parts)))
    ret=subprocess.run([os.environ['PA_PILOT'],k,*names],env=dict(os.environ,PA_PRODUCTION=str(int(production))))
    sys.exit(ret.returncode)
