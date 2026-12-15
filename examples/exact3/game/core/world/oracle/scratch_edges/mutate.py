from pathlib import Path
import os
import subprocess

edits = {
    'clearing': ('if not gc_scratch_clear(edit slots:, loan:)', 'if false'),
    'counter': ('game[1]=old', 'game[1]=old+1'),
    'cache': ('game[2]=0', 'game[2]=1'),
    'rebuild': ('edit game:, op: 3)', 'edit game:, op: 2)'),
    'load': ('game[1]=frame.read_u64_le(at+5)', 'game[1]=1'),
    'revision': ('tick: p.tick)', 'tick: p.tick+1)'),
    'poison': ('ok: false, fault: 0): return 6', 'ok: true, fault: 0): return 6'),
    'step': ('GcStatus.Poisoned: return 1', 'GcStatus.Poisoned: return 0'),
    'pose': ('at: 48+4*i, kind: 9, bits: 0x3f800000', 'at: 48+4*i, kind: 9, bits: 0'),
    'serial': ('tick:, seed: 1, args_shape:', 'tick:, seed: 2, args_shape:'),
}
src = Path('driver.lsrk').read_text()
for name, (old, new) in edits.items():
    assert src.count(old) == 1, (name, old)
    Path('changed.lsrk').write_text(src.replace(old, new))
    with Path(f'change-{name}.log').open('w') as log:
        subprocess.run([os.environ['LASER'], 'build', 'changed.lsrk', '--release', '--lean',
                        '--target=wasm32', '-o', 'changed.wasm'], stdout=log, check=True)
        subprocess.run(['node', str(Path(__file__).with_name('wasm.mjs')), 'changed.wasm'],
                       stdout=log, check=True)
    print('rejected', name, flush=True)
