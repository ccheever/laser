"""Compare the copy made by kmutate against the committed Rust answers."""
from pathlib import Path
import os,subprocess,tempfile,shutil
with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as d:
    shutil.copyfile('vendor/base/006/fields.lsrk',Path(d,'fields.lsrk'))
    from assembly import assemble
    body=assemble()
    src=Path(d,'mutation.lsrk')
    src.write_text(body+'\n'+Path('oracle/private.lsrk').read_text()+'\n'+Path('oracle/boundaries.lsrk').read_text())
    wasm=Path(d,'mutation.wasm')
    subprocess.run([os.environ['LASER'],'build',src,'--release','--lean','--target=wasm32','-o',wasm],check=True)
    subprocess.run(['node','oracle/wasm.mjs',wasm],check=True,env=dict(os.environ,BINDINGS_LIMITS='1'))
