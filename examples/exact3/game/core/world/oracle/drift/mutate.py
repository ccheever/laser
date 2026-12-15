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
    'selection': ('if i%6==0: continue', 'if i%6!=0: continue'),
    'center': ('center: f32=15.5', 'center: f32=15.0'),
    'row': ('u32_to_f64(i/32)', 'u32_to_f64(i/31)'),
    'mover': ('if i%2!=0: continue', 'if i%3!=0: continue'),
    'horizontal_key': ('purpose: b"vx"', 'purpose: b"vy"'),
    'vertical_key': ('purpose: b"vy"', 'purpose: b"vx"'),
    'phase': ('purpose: b"phase"', 'purpose: b"Phase"'),
    'key': ('gc_roll_key_words_u64(as_u64(i))', 'gc_roll_key_words_u64(as_u64(i)+1)'),
    'rate': ('rate: f32=60.0', 'rate: f32=59.0'),
    'edit': ('for i in 0..<70:', 'for i in 0..<69:'),
    'pending': ('if i==5: tick=421', 'if i==5: tick=420'),
    'axis': ('word: 0xbf800000', 'word: 0x3f800000'),
    'args': ('pos: 9, word: 3', 'pos: 9, word: 2'),
    'wind': ('wind[0]=1', 'wind[0]=0'),
    'column': ('total: bodies)', 'total: drifters)'),
    'liveness': ('alive=alive+%gc_twin_finish(index)', 'alive=gc_twin_finish(index)'),
    'drifters': ('value: phases[i]', 'value: 0'),
    'body_velocity': ('lo: data[at+2], hi: data[at+3]', 'lo: data[at+3], hi: data[at+2]'),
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
