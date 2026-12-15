"""Refuse each edit at a specific comparison in the Wasm replay."""
from pathlib import Path
import os
import subprocess

edits = {
    'first_value': ('key: first, value: 100', 'key: first, value: 101', 'wire'),
    'second_value': ('key: next, value: 200', 'key: next, value: 201', 'wire'),
    'reused_generation': ('rows[9*i]=w[at]', 'rows[9*i]=0', 'wire'),
    'map_identity': ('id: gc_paged_map_shape(false), fields: 1', 'id: gc_paged_map_shape(true), fields: 1', 'wire'),
    'entry_shape': ('id: gc_paged_map_shape(true), fields: 2', 'id: gc_paged_map_shape(false), fields: 2', 'wire'),
    'resource_presence': ('data[0]=1', 'data[0]=0', 'wire'),
    'tag': ('b"llp1183_020.Tag"), total: alive', 'b"llp1183_020.Tag"), total: 0', '11'),
    'hash': ('data: notes, rounds: 1', 'data: notes.tail(1), rounds: 1', '11'),
    'reload_time': ('notes: copy.as_slice().take(size), tick: p.tick', 'notes: copy.as_slice().take(size), tick: p.tick+1', '54'),
    'reload_layout': ('src: buf.take(size).tail(1), layout: 2', 'src: buf.take(size).tail(1), layout: 1', '51'),
    'reload_resource': ('copy[0]=1', 'copy[0]=0', '54'),
    'release': ('if not gc_pages_drop(edit p: owner, m:) or owner[0]!=owner[2]: return 52', 'if owner[0]!=owner[2]: return 52', '52'),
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
