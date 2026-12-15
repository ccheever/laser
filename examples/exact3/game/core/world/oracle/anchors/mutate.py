"""Require a particular divergence after each edit to a K operation."""
from pathlib import Path
import os
import subprocess

edits = {
    'first_column': ('value: column[2*i+1]', 'value: column[2*i]', 9),
    'order': ('word: as_u64(i))\n\t\ttotal=total', 'word: as_u64(4-i))\n\t\ttotal=total', 9),
    'id': ('id: input.read_u64_le(0)', 'id: 0', 9),
    'clock': ('gc_stage_columns(store:, tick: 0)', 'gc_stage_columns(store:, tick: 1)', 9),
    'held': ('loan:, value: 10)', 'loan:, value: 9)', 9),
    'initial': ('column[2*i+1]=i', 'column[2*i+1]=i+test', 10),
    'generation': ('column[2*next.index]=next.generation', 'column[2*next.index]=0', 13),
    'late': ('column[2*next.index+1]=9', 'column[2*next.index+1]=8', 13),
    'allocator': ('store[i]=checkpoint[i]', 'if i!=gc_world_slot(2): store[i]=checkpoint[i]', 14),
    'restore': ('column[i]=checkpoint[176+i]', 'if i!=5: column[i]=checkpoint[176+i]', 14),
}
src = Path('driver.lsrk').read_text()
for name, (old, new, result) in edits.items():
    assert src.count(old) == 1, (name, old)
    Path('changed.lsrk').write_text(src.replace(old,new))
    with Path(f'{name}.log').open('w') as log:
        subprocess.run([os.environ['LASER'], 'build', 'changed.lsrk', '--release', '--lean',
                        '--target=wasm32', '-o', 'changed.wasm'], stdout=log, check=True)
        subprocess.run(['node', str(Path(__file__).with_name('wasm.mjs')), str(result)],
                       stdout=log, check=True)
    print('rejected',name,flush=True)
