"""Count only test failures after a successfully loaded K source."""
import os
from pathlib import Path
import subprocess

source = Path('missing_tests.lsrk').read_text()
edits = {
    'vacant': ('return alive and stored==expected', 'return stored==expected'),
    'recycled': ('return alive and stored==expected', 'return alive'),
    'high_bit': ('return alive and stored==expected',
                 'return alive and (stored&2147483647)==(expected&2147483647)'),
    'occupied': ('return alive and stored==expected', 'return not alive and stored==expected'),
    'read_as_write': ('let loan=gc_world_ref(store:', 'let loan=gc_world_get_mut(store:'),
    'write_as_read': ('let loan=gc_world_get_mut(store:', 'let loan=gc_world_ref(store:'),
    'refusal': ('if loan.status!=1: return GcRequired', 'if loan.status==1: return GcRequired'),
    'capacity_fault': ('if n==0: return GcRequired(loan: gc_guard_refused(3)', 'if n==0: return GcRequired(loan: gc_guard_refused(1)'),
    'stale': ('if alive:', 'if not alive:'),
    'prefix': ('src: b"entity "', 'src: b"Entity "'),
    'separator': ('text[p]=118', 'text[p]=86'),
    'generation': ('n: as_u64(generation)', 'n: as_u64(index)'),
    'index': ('n: as_u64(index)', 'n: as_u64(generation)'),
    'name': ('at: p, src: name)', 'at: p, src: b"")'),
    'capacity': ('name.len>text.len-64', 'name.len>=text.len-64'),
    'short': ('if text.len<64', 'if text.len<65'),
    'length': ('text.len-64', 'text.len-63'),
    'suffix': ('return gd_copy(edit dst: text, at: p, src: b"`")', 'return p'),
}
for key, (old, new) in edits.items():
    assert source.count(old) == 1, (key,old)
    Path('changed.lsrk').write_text(source.replace(old,new))
    p = subprocess.run([os.environ['LASER'],'test','changed.lsrk','--target=native64'],
                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    Path(key+'.log').write_text(p.stdout)
    assert p.returncode and any('FAIL test_gc_'+name in p.stdout for name in ('missing_', 'require_')), (key,p.stdout[-300:])
    print('rejected',key,flush=True)
