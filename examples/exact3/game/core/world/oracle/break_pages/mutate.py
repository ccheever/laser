"""Refuse incorrect page offsets, counts and overflow behavior."""
from pathlib import Path
import os
import subprocess

source = Path('tests.lsrk').read_text()
owner = (Path(__file__).parents[2]/'break_pages.lsrk').read_text()
assert source.count(owner)==1
edits = {
    'slot': ('offset&255', 'offset&127'),
    'page': ('offset>>8', 'offset>>9'),
    'overflow': ('extra>18446744073709551615-offset', 'extra>=18446744073709551615-offset'),
    'wrap': ('if extra>', 'if extra=='),
    'advance': ('count: 0, end: offset', 'count: 0, end: 0'),
    'absent': ('count: 0, end: offset', 'count: 1, end: offset'),
    'room': ('256-slot', '255-slot'),
    'limit': ('extra<as_u64(room)', 'extra>as_u64(room)'),
    'tail': ('count=as_u32(extra)', 'count=room'),
    'cursor': ('offset+as_u64(count)', 'offset+as_u64(count)+1'),
}
for name, (old, new) in edits.items():
    assert owner.count(old) == 1, (name,old)
    Path('changed.lsrk').write_text(source.replace(owner, owner.replace(old, new)))
    p = subprocess.run([os.environ['LASER'], 'test', 'changed.lsrk', '--target=native64'],
                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    Path(name+'.log').write_text(p.stdout)
    assert p.returncode and 'FAIL test_gc_break_' in p.stdout, (name, p.stdout[-240:])
    print('rejected',name,flush=True)
