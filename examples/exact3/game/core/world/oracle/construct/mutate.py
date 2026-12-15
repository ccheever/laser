"""Require semantic failures at the trace or the private acknowledgement tests."""
from pathlib import Path
import os
import subprocess

edits = {
    'publish': ('plan.action=2', 'plan.action=1'),
    'pose': ('plan.list=pose', 'plan.list=0'),
    'none': ('plan.listed=present[i]==1', 'plan.listed=present[i]==0'),
    'key': ('plan.list=ids[i]', 'plan.list=0'),
    'epoch': ('tick: 0, seed:, posed: 0', 'tick: 1, seed:, posed: 0'),
    'seed': ('tick: 0, seed:, posed: 0', 'tick: 0, seed: 0, posed: 0'),
    'revision': ('tick: 0, seed:, posed: 0', 'tick: 0, seed:, posed: 1'),
    'order': ('next.slot=slot+1', 'next.slot=slot'),
    'unwind': ('plan.action=3', 'plan.action=2'),
    'ack': ('plan.slot!=slot', 'false'),
    'invalid': ('present[i]>1', 'present[i]>2'),
    'rollback': ('if not gc_world_request(edit plan: next', 'if gc_world_request(edit plan: next'),
}
src = Path('construct_tests.lsrk').read_text()
for name, (old, new) in edits.items():
    assert src.count(old) == 1, name
    Path('changed.lsrk').write_text(src.replace(old,new))
    p = subprocess.run([os.environ['LASER'], 'test', 'changed.lsrk', '--target=native64'],
                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    Path(f'{name}.log').write_text(p.stdout)
    assert p.returncode and 'FAIL test_gc_construct_' in p.stdout, (name,p.stdout[-300:])
    print('rejected',name,flush=True)
