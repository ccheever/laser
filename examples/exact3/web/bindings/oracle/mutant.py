"""Compare the copy made by kmutate against the committed Rust answers."""
from pathlib import Path
import os,subprocess,tempfile,shutil
with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as d:
    shutil.copyfile('vendor/base/006/fields.lsrk',Path(d,'fields.lsrk'))
    body='\n'.join(Path(p).read_text() for p in Path('order').read_text().splitlines())
    src=Path(d,'mutation.lsrk')
    src.write_text(body+'\n'+Path('oracle/private.lsrk').read_text())
    wasm=Path(d,'mutation.wasm')
    subprocess.run([os.environ['LASER'],'build',src,'--release','--lean','--target=wasm32','-o',wasm],check=True)
    subprocess.run(['node','oracle/wasm.mjs',wasm],check=True)
