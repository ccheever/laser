"""Only a completed Wasm call reporting a trace mismatch counts."""
from pathlib import Path
import os
import subprocess

here = Path(__file__).resolve().parent
source = Path('map_driver.lsrk').read_text()
edits = {
    'copy_hold': ('p[node]=p[node]+1\n\tlet fresh=gc_pages_publish',
                  'p[node]=p[node]+2\n\tlet fresh=gc_pages_publish'),
    'split': ('p[right+2]=17', 'p[right+2]=16'),
    'rows': ('p[i+1]=as_u64(value)\n\t\tif as_u64(slot)', 'p[i+1]=0\n\t\tif as_u64(slot)'),
    'replace': ('slot: old.slot, status: 1', 'slot: 0, status: 1'),
    'pop': ('result.slot=old.slot', 'result.slot=0'),
    'absent': ('if r.kind==0 and op!=0: return gc_pages_change(status: 0',
               'if r.kind==0 and op!=0: return gc_pages_change(status: 1'),
    'tail': ('key: tail.key, value: tail.slot', 'key: tail.key, value: 0'),
    'lookup': ('return gc_pages_at(p:, m:, r:)\n\nfn gc_paged_map_contains_key',
               'return r\n\nfn gc_paged_map_contains_key'),
    'empty': ('return gc_paged_map_len(p:, h: m.index)==0', 'return gc_paged_map_len(p:, h: m.index)!=0'),
    'iterate': ('return gc_pages_seek(p:, h: m.index, edit path:, mode: 2, answer: 0)',
                'return gc_paged_map_range(p:, m:, start: 1, edit path:)'),
    'digest': ('let value=gd_finish(v: sip, rounds: 1, final_rounds: 3)',
               'let value=gd_finish(v: sip, rounds: 1, final_rounds: 2)'),
    'release': ('return gc_pages_release(edit p:, h: m.index)', 'return true'),
}
failed = []
for name, (old, new) in edits.items():
    assert source.count(old) == 1, (name, old)
    Path('map_fault.lsrk').write_text(source.replace(old, new))
    with Path('map_' + name + '.log').open('w') as log:
        subprocess.run([os.environ['LASER'], 'build', 'map_fault.lsrk', '--lean', '--release',
                        '--target=wasm32', '-o', 'mutant.wasm'], stdout=log, stderr=subprocess.STDOUT,
                       check=True)
        result = subprocess.run(['node', here/'wasm.mjs', 'mutant.wasm'], stdout=log,
                                stderr=subprocess.STDOUT)
    if result.returncode:
        failed.append(name)
        print('surviving or invalid mutation', name, flush=True)
    else:
        print('rejected', name, flush=True)
assert not failed, failed
