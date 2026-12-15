"""Refuse edits to live ordering, writer exclusivity and stale checks."""
import os
from pathlib import Path
import subprocess

edits = {
    'size': ('column.len/3', 'column.len/4'),
    'end': ('cursor.next>=cursor.rows', 'cursor.next+1>=cursor.rows'),
    'busy': ('if cursor.held:', 'if not cursor.held:'),
    'active': ('if not cursor.held: return false', 'if not cursor.held: return true'),
    'generation': ('column[at+1]==writer.generation', 'column[at+1]!=writer.generation'),
    'target': ('column[at+1]!=target.generation', 'column[at+1]==target.generation'),
    'gap': ('column[at]!=target.index', 'column[at]==target.index'),
    'current': ('if low==cursor.writer:', 'if low!=cursor.writer:'),
    'skip': ('if i>=cursor.writer:', 'if i>cursor.writer:'),
    'ordinal': ('ordinal>=cursor.rows-1', 'ordinal>cursor.rows-1'),
    'write': ('column[cursor.writer*3+2]=value', 'column[cursor.writer*3+2]=0'),
    'release': ('cursor.held=false', 'cursor.held=true'),
}
text = Path('lend_tests.lsrk').read_text()
for name, (old, new) in edits.items():
    assert text.count(old) == 1
    f = Path(f'lend_{name}.lsrk')
    f.write_text(text.replace(old, new))
    p = subprocess.run([os.environ['LASER'], 'test', str(f), '--target=native64'],
                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    f.with_suffix('.log').write_text(p.stdout)
    if p.returncode == 0 or 'FAIL test_gc_' not in p.stdout:
        raise SystemExit(f'Surviving or invalid mutation {name}\n{p.stdout[:350]}')
    f.unlink()
    print('rejected', name, flush=True)
