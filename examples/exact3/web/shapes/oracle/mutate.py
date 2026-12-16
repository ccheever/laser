"""Compile the changed source and replay the committed data on Wasm."""
import os,subprocess,sys,shutil
from pathlib import Path
from tempfile import TemporaryDirectory
with TemporaryDirectory() as tmp:
    dest=Path(tmp)
    for path in ['types.lsrk','text.lsrk','fields.lsrk','number.lsrk','plan_view.lsrk','radix.lsrk','pull.lsrk','json.lsrk']:
        shutil.copy(path,dest)
    files=[Path('writer.lsrk')]+sorted(p for p in Path('.').glob('*.lsrk') if p.name not in ['writer.lsrk','types.lsrk','text.lsrk','fields.lsrk','number.lsrk','plan_view.lsrk','radix.lsrk','pull.lsrk','json.lsrk'])
    src=dest/'fault.lsrk'
    src.write_text('\n'.join(p.read_text() for p in files))
    source=src.read_text()
    src.write_text(source+'\n'+Path('oracle/private.lsrk').read_text())
    wasm=dest/'fault.wasm'
    subprocess.run([os.environ['LASER'],'build',src,'--target=wasm32','--lean','--release','-o',wasm],check=True)
    subprocess.run(['node','oracle/wasm.mjs',wasm,'private'],check=True)
