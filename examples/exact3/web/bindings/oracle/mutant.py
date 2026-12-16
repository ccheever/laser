"""Compare the copy made by kmutate against the committed Rust answers."""
from pathlib import Path
import os,subprocess,tempfile,shutil
with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as d:
    shutil.copyfile(os.environ.get('WEB_BINDINGS_TYPES','../types.lsrk'),Path(d,'types.lsrk'))
    shutil.copyfile('vendor/base/007/fields.lsrk',Path(d,'fields.lsrk'))
    from assembly import assemble
    from faults import with_limits
    body=assemble()
    src=Path(d,'mutation.lsrk')
    from allocation import allocation_tests
    src.write_text(with_limits(body)+allocation_tests(body)+'\n'+Path('oracle/constant_limits.lsrk').read_text()+'\n'+Path('oracle/observe_limits.lsrk').read_text())
    wasm=Path(d,'mutation.wasm')
    subprocess.run([os.environ['LASER'],'build',src,'--release','--lean','--target=wasm32','-o',wasm],check=True)
    subprocess.run(['node','oracle/wasm.mjs',wasm],check=True,env=dict(os.environ,BINDINGS_LIMITS='1'))
