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

# The closed game only reads its own, already compared compressed output.
# These edits affect the new owner or the first step after transfer.
loads = {
    'storage': ('if storage!=2: return GD_NONE', 'if storage==2: return GD_NONE', 5110),
    'sparse_stride': ('who!=6*i', 'who!=5*i', 5109),
    'phase_copy': ('phases[who]=buf.read_u32_le(204+i*4)', 'phases[who]=buf.read_u32_le(204)', 5115),
    'range': ('buf.read_u32_le(8)!=150', 'buf.read_u32_le(8)!=149', 5111),
    'velocity_copy': ('buf.read_u32_le(12+16*i+j*4)', 'buf.read_u32_le(12+16*i)', 5115),
    'resource': ('buf[0]!=1: return 5113', 'buf[0]!=0: return 5113', 5113),
    'next_tick': ('root: 4, tick: as_u32(p.tick)): return 5116', 'root: 4, tick: 1): return 5116', 5117),
    'post_step': ('phases:, root: 4, tick: 3)!=hashes', 'phases:, root: 4, tick: 2)!=hashes', 5117),
}
for name, (old, new, code) in loads.items():
    assert source.count(old) == 1, (name,old)
    Path('changed.lsrk').write_text(source.replace(old, new))
    with Path(f'wide-{name}.log').open('w') as stream:
        subprocess.run([os.environ['LASER'], 'build', 'changed.lsrk', '--lean', '--release',
                        '--target=wasm32', '-o', 'changed.wasm'], stdout=stream, check=True)
        subprocess.run(['node', Path(__file__).with_name('wide.mjs'), 'changed.wasm',
                        str(code)], stdout=stream, check=True)
    print('rejected',name,flush=True)
