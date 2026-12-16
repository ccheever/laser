"""Run the fast vector subset and reuse that exact Wasm in the full stage."""
from pathlib import Path
import os,subprocess,tempfile,shutil,sys
from assembly import assemble
from faults import with_limits
from allocation import allocation_tests

fast='--fast' in sys.argv
# kmutate creates a private copy for each edit and uses the same copy for
# both commands. Outside a sweep an isolated recheck always builds afresh.
with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as d:
    folder=Path('.sweep') if os.getenv('KMUTATE_ROOT') else Path(d)
    folder.mkdir(exist_ok=True)
    wasm=folder/'mutation.wasm'
    if fast or not wasm.exists():
        shutil.copyfile(os.environ.get('WEB_BINDINGS_TYPES','../types.lsrk'),folder/'types.lsrk')
        from assembly import stage_shared
        stage_shared(folder)
        shutil.copyfile('vendor/base/007/fields.lsrk',folder/'fields.lsrk')
        body=assemble()
        src=folder/'mutation.lsrk'
        src.write_text(with_limits(body)+allocation_tests(body)+'\n'+Path('oracle/constant_limits.lsrk').read_text()+'\n'+Path('oracle/observe_limits.lsrk').read_text())
        subprocess.run([os.environ['LASER'],'build',src,'--release','--lean','--target=wasm32','-o',wasm],check=True)
    env=dict(os.environ,BINDINGS_LIMITS='1')
    if fast: env['BINDINGS_FAST']='parts'
    subprocess.run(['node','oracle/wasm.mjs',wasm],check=True,env=env)
