"""Count only completed, successfully built mutations returning a mismatch."""
from pathlib import Path
import os
import subprocess

here = Path(__file__).resolve().parent
body = Path('drift_driver.lsrk').read_text()
edits = {
    'release': ('roots[root*3+i]=0', 'roots[root*3+i]=1'),
    'shared': ('page: old)==1', 'page: old)<=2'),
    'copy': ('for j in 0..<256:', 'for j in 0..<252:'),
    'roll': ('purpose: b"jitter"', 'purpose: b"jitteR"'),
    'tick': ('tick: as_u64(tick), index: 0', 'tick: as_u64(tick)+1, index: 0'),
    'turn': ('gm_sin_cos(phase+time)', 'gm_sin_cos(phase-time)'),
    'vertical': ('gc_drift_signed(jitter>>13)', 'gc_drift_signed(jitter>>12)'),
    'held': ('if held==after:', 'if held!=after:'),
    'selection': ('if input.read_u32_le(24+i*32)!=0:', 'if input.read_u32_le(24+i*32)==0:'),
    'edit': ('for i in 0..<70:', 'for i in 0..<69:'),
    'fork': ('src: 0, dst: 3', 'src: 1, dst: 3'),
    'restore': ('src: 1, dst: 0', 'src: 3, dst: 0'),
    'wide': ('data[dst+j]=data[src+j]', 'data[dst+j]=data[src]'),
    'late': ('root: 3, tick: 4): return 60016', 'root: 3, tick: 3): return 60016'),
}
for name, (old, new) in edits.items():
    assert body.count(old) == 1, (name, old)
    Path('changed.lsrk').write_text(body.replace(old, new))
    with Path('change-'+name+'.log').open('w') as stream:
        subprocess.run([os.environ['LASER'], 'build', 'changed.lsrk', '--lean', '--release',
                        '--target=wasm32', '-o', 'changed.wasm'], check=True,
                       stdout=stream, stderr=subprocess.STDOUT)
        subprocess.run(['node', here/'wasm.mjs', 'changed.wasm'], check=True,
                       stdout=stream, stderr=subprocess.STDOUT)
    print('rejected', name, flush=True)
