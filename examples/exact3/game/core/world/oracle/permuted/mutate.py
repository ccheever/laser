"""The control must detect a changed traversal even if the final hashes agree."""
from pathlib import Path
import os
import subprocess

edits = {
    'linear': ('permute: arm==1)', 'permute: false)', 2),
    'seed': ('let seed=input.read_u64_le(8)', 'let seed=input.read_u64_le(8)+%1', 1),
    'shift': ('shift: 9, permute:', 'shift: 10, permute:', 1),
    'counts': ('mask: 7, expected:', 'mask: 3, expected:', 1),
    'turns': ('mask: 8, expected:', 'mask: 15, expected:', 1),
    'carry': ('start: counts, permute:', 'start: 0, permute:', 1),
    'count_word': ('let value=rows[at+3]*%31+%step', 'let value=rows[at+3]*%29+%step', 1),
    'heat_word': ('rows[at+2]+%(value>>7)', 'rows[at+2]+%(value>>6)', 1),
    'spin': ('let product=gc_twins_math_q_mul(a: spin, b: q)', 'let product=gc_twins_math_q_mul(a: q, b: spin)', 1),
    'rise': ('let rise: f32=0.25', 'let rise: f32=0.5', 1),
    'paired': ('hashes.at(tick)!=hash:', 'hashes.at(tick)==hash:', 1),
    'divergence': ('if first!=input.read_u32_le(16):', 'if first==input.read_u32_le(16):', 1),
}
source = Path('driver.lsrk').read_text()
for name, (old, new, occurrences) in edits.items():
    assert source.count(old) == occurrences, (name, old)
    Path('mutant.lsrk').write_text(source.replace(old, new, occurrences))
    with Path(f'{name}.log').open('w') as log:
        subprocess.run([os.environ['LASER'], 'build', 'mutant.lsrk', '--release', '--lean',
                        '--target=wasm32', '-o', 'mutant.wasm'], stdout=log, check=True)
        subprocess.run(['node', str(Path(__file__).with_name('wasm.mjs')), 'mutant.wasm'],
                       stdout=log, check=True)
    print('rejected', name, flush=True)
