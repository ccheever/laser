"""Require a failed ordinal assertion for each edit."""
from pathlib import Path
import os
import subprocess

source = Path('tests.lsrk').read_text()
edits = {
    'past': ('if k<count: return 0', 'if k<=count: return 0'),
    'valid': ('if k<count: return 0', 'if false: return 0'),
    'loan': ('text.len<72', 'text.len<=72'),
    'short': ('text.len<72', 'text.len<71'),
    'kind': ('if row: return gd_copy', 'if not row: return gd_copy'),
    'length': ('text.tail_mut(p), n: as_u64(count)', 'text.tail_mut(p), n: as_u64(k)'),
    'index': ('text.tail_mut(p), n: as_u64(k)', 'text.tail_mut(p), n: as_u64(count)'),
    'row': ('one of its own', 'one of the batch'),
    'suffix': ('src: b" but the index is "', 'src: b" but index is "'),
}
for name, (old, new) in edits.items():
    assert source.count(old) == 1, (name,old)
    Path('changed.lsrk').write_text(source.replace(old, new))
    p = subprocess.run([os.environ['LASER'], 'test', 'changed.lsrk', '--target=native64'],
                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    Path(name+'.log').write_text(p.stdout)
    assert p.returncode and 'FAIL test_gc_ordinal_' in p.stdout, (name, p.stdout[-240:])
    print('rejected',name,flush=True)
