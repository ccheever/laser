"""Small direct K replays for changed files. No Cargo or live filesystem."""
from pathlib import Path
import os, shutil, subprocess, sys, tempfile

src = Path(__file__).resolve().parent.parent
def fixed(name, full=False):
    tmp = Path(os.environ['CARGO_TARGET_DIR'])/'xtc/storage/tmp'
    tmp.mkdir(exist_ok=True, parents=True)
    with tempfile.TemporaryDirectory(dir=tmp) as temp:
        d = Path(temp)
        shutil.copyfile(src.parent/'types.lsrk',d/'types.lsrk')
        code = (src/(name+'.lsrk')).read_text()+'\n'+(src/'oracle/fixed'/(name+'.lsrk')).read_text()
        code += f'\n@export_abi\npub fn xtc_probe() -> bool:\n\tfacets no_gc, fuel\n\treturn test_xtc_{name}()\n'
        (d/'probe.lsrk').write_text(code)
        laser = os.environ['LASER']
        def run(*args):
            r = subprocess.run(args,cwd=d,capture_output=True,text=True)
            if r.returncode:
                raise RuntimeError(r.stdout[-500:]+r.stderr[-1000:])
            return r.stdout+r.stderr
        run(laser,'build','probe.lsrk','--release','--lean','--target=wasm32','-o','probe.wasm')
        run('node','-e',"""const {exports:m}=new WebAssembly.Instance(new WebAssembly.Module(require('fs').readFileSync('probe.wasm')))
m.memory.grow(1)
const p=m.__heap_base.value
if (m.laser_xtc_probe(p) || new Uint8Array(m.memory.buffer)[p]!==1) throw Error('storage probe failed')""")
        if full:
            log = run(laser,'test','probe.lsrk')
            assert '1/1 passed' in log,log[-500:]
        print('storage fixed',name,'passed',flush=True)
if __name__=='__main__':
    fixed(sys.argv[1], '--full' in sys.argv)
