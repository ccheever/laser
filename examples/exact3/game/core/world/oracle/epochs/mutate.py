"""Refuse epoch, output and loan guard edits."""
from pathlib import Path
import os
import subprocess

source = Path('tests.lsrk').read_text()
edits = {
    'header': ('if slots.len<4 or slots[1]', 'if slots.len<=4 or slots[1]'),
    'types': ('or slots[1]>as_u64((slots.len-4)/6)', 'or slots[1]>=as_u64((slots.len-4)/6)'),
    'advance': ('if gc_scratch_begin(edit slots:): return 0', 'if false: return 0'),
    'held': ('if slots[0]!=GC_SCRATCH_MAX:', 'if false:'),
    'end': ('if slots[0]==GC_SCRATCH_MAX: return false', 'if slots[0]>=GC_SCRATCH_MAX-1: return false'),
    'message': ('scratch epochs exhausted', 'scratch epoch exhausted'),
    'short': ('if text.len<message.len:', 'if text.len<=message.len:'),
    'tick': ('slots[0]+=1', 'slots[0]+=0'),
}
for name, (old, new) in edits.items():
    assert source.count(old) == 1, (name,old)
    Path('changed.lsrk').write_text(source.replace(old, new))
    p = subprocess.run([os.environ['LASER'], 'test', 'changed.lsrk', '--target=native64'],
                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    Path(name+'.log').write_text(p.stdout)
    assert p.returncode and 'FAIL test_gc_epoch_' in p.stdout, (name, p.stdout[-240:])
    print('rejected',name,flush=True)
