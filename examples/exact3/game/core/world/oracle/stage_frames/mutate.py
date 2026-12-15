"""Refuse each edit at a specific comparison in the Wasm replay."""
from pathlib import Path
import os
import subprocess

edits = {
    'generations': ('gc_twin_scalar(index:, value: store[at])', 'gc_twin_scalar(index:, value: store[at]+1)', '20'),
    'presence': ('if store[at+2]==0: continue', 'if store[at+2]==1: continue', '20'),
    'translation': ('lo: gd_canonical32(store[lo])', 'lo: gd_canonical32(store[lo+1])', '24'),
    'active': ('if store[at+1]==0: continue', 'if store[at+1]==1: continue', '20'),
    'wire_pose': ('bits: as_u64(store[at+3+i])', 'bits: as_u64(store[at+2+i])', 'wire'),
    'wire_live': ('rows[0]=store[at]', 'rows[0]=store[at]+1', 'wire'),
    'wire_seed': ('tick: 0, seed: 1, args_shape:', 'tick: 0, seed: 2, args_shape:', 'wire'),
    'after_drop': ('store[2]=0\n\tstore[3]=0', 'if store[2]==3: store[gc_world_slot(0)+3]=1\n\tstore[2]=0\n\tstore[3]=0', '21'),
    'time': ('gc_stage_digest(store:, tick:)', 'gc_stage_digest(store:, tick: 0)', '24'),
    'batch': ('store[0]+=n', 'store[0]+=1', '14'),
}
source = Path('driver.lsrk').read_text()
for name, (old, new, result) in edits.items():
    assert source.count(old) == 1, (name, old)
    Path('changed.lsrk').write_text(source.replace(old, new))
    with Path(f'change-{name}.log').open('w') as log:
        subprocess.run([os.environ['LASER'], 'build', 'changed.lsrk', '--release', '--lean',
                        '--target=wasm32', '-o', 'changed.wasm'], stdout=log, check=True)
        subprocess.run(['node', str(Path(__file__).with_name('wasm.mjs')), result],
                       stdout=log, check=True)
    print('rejected', name, flush=True)
