"""Rebuild the mutated sources with the same external declarations and vectors."""
from pathlib import Path
import os,subprocess,sys
root=Path(os.environ['MG_ROOT'])
source=(root/'joined.lsrk').read_text()
source=source[:source.index('@export_abi\npub fn cs_is_retired(')]
for name in Path('sources.txt').read_text().splitlines():
    source+=Path(name).read_text().rstrip()+'\n'
Path('trial.lsrk').write_text(source)
with open('migration.lsrk','w') as f:
    subprocess.run([sys.executable,'oracle/focus.py','trial.lsrk','--abi'],check=True,stdout=f)
subprocess.run([os.environ['LASER'],'build','migration.lsrk','--lean','--release','--target=wasm32'],check=True,stdout=subprocess.DEVNULL)
subprocess.run(['node',Path('oracle/wasm.js').resolve(),Path('migration.wasm').resolve()],cwd=root,check=True)
