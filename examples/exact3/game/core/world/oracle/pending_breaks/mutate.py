"""Refuse edits only through the break assertions."""
from pathlib import Path
import os
import subprocess

source = Path('tests.lsrk').read_text()
edits = {
    'length': ('used=queue[0]\n\t\tif used', 'used=0\n\t\tif used'),
    'extra': ('used+as_u64(extra)+1', 'used+as_u64(extra)'),
    'wrap': ('required>4294967295', 'required>=4294967295'),
    'fit': ('required<=as_u64(queue.len)', 'required<as_u64(queue.len)'),
    'grow': ('doubled=as_u64(queue.len)*2', 'doubled=as_u64(queue.len)*3'),
    'full': ('used>=as_u64(queue.len-1)', 'used+1>=as_u64(queue.len-1)'),
    'index': ('as_u64(index)|(as_u64(generation)', 'as_u64(0)|(as_u64(generation)'),
    'generation': ('as_u64(generation)<<32', 'as_u64(generation)<<31'),
    'count': ('queue[0]=used+1', 'queue[0]=used'),
    'invalid': ('if used>=as_u64(queue.len): return 4294967295', 'if used>as_u64(queue.len): return 4294967295'),
    'release': ('queue[0]=0', 'queue[0]=used'),
    'prefix': ('return as_u32(used)', 'return 0'),
    'ordinal': ('pair=queue[ordinal+1]', 'pair=queue[ordinal]'),
    'decode': ('as_u32(pair>>32)', 'as_u32(pair>>33)'),
}
for name, (old, new) in edits.items():
    assert source.count(old) == 1, (name,old)
    Path('changed.lsrk').write_text(source.replace(old, new))
    p = subprocess.run([os.environ['LASER'], 'test', 'changed.lsrk', '--target=native64'],
                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    Path(name+'.log').write_text(p.stdout)
    assert p.returncode and 'FAIL test_gc_pending_' in p.stdout, (name, p.stdout[-240:])
    print('rejected',name,flush=True)
