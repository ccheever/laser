"""Only a byte mismatch in the intended section counts as a rejection."""
from pathlib import Path
import os
import subprocess

source = Path('frame_driver.lsrk').read_text()
edits = {
    'seeded': ('bits: 13521624477006816125', 'bits: 13521624477006816124', 40, 127),
    'clock': ('tick: 2, seed: GC_DRIFT_SEED', 'tick: 3, seed: GC_DRIFT_SEED', 594, 602),
    'allocator': ('at: 0, size: 150)', 'at: 0, size: 149)', 639, 1267),
    'sparse': ('size: as_u64(6*i)', 'size: as_u64(5*i)', 1279, 1583),
    'phase': ('bits: as_u64(phases[6*i])', 'bits: as_u64(phases[i])', 1279, 1583),
    'velocity': ('bits: as_u64(data[at+j])', 'bits: as_u64(data[at])', 1595, 4007),
    'wind': ('wind[0]=1\n\treturn gd_bytes', 'wind[0]=0\n\treturn gd_bytes', 4011, 4024),
    'event': ('if i==5: tick=421', 'if i==5: tick=420', 4028, 4199),
}
for name, (old, new, low, high) in edits.items():
    assert source.count(old) == 1, (name,old)
    Path('changed.lsrk').write_text(source.replace(old, new))
    with Path(f'frame-{name}.log').open('w') as stream:
        subprocess.run([os.environ['LASER'], 'build', 'changed.lsrk', '--lean', '--release',
                        '--target=wasm32', '-o', 'changed.wasm'], stdout=stream, check=True)
        subprocess.run(['node', Path(__file__).with_name('frame.mjs'), 'changed.wasm',
                        str(low), str(high)], stdout=stream, check=True)
    print('rejected',name,flush=True)
