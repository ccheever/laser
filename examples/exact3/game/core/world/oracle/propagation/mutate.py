"""Refuse each step, rollback and adoption edit with a test failure."""
from pathlib import Path
import os
import subprocess

source = Path('tests.lsrk').read_text()
edits = {
    'nested': ('if cursor.running: return false\n\tcursor.pending', 'if false: return false\n\tcursor.pending'),
    'sample': ('cursor.pending=revision', 'cursor.pending=cursor.published'),
    'early': ('cursor.running=true', 'cursor.published=revision\n\tcursor.running=true'),
    'active': ('cursor.running=true', 'cursor.running=false'),
    'idle': ('if not cursor.running: return false', 'if false: return false'),
    'rollback': ('if completed:', 'if true:'),
    'publish': ('if completed:', 'if false:'),
    'pending': ('cursor.pending=0', 'cursor.pending=1'),
    'release': ('cursor.running=false', 'cursor.running=true'),
    'admit': ('if cursor.running: return false\n\tcursor.published', 'if false: return false\n\tcursor.published'),
    'restore': ('cursor.published=revision', 'cursor.published=cursor.pending'),
}
for name, (old, new) in edits.items():
    assert source.count(old) == 1, (name,old)
    Path('changed.lsrk').write_text(source.replace(old, new))
    p = subprocess.run([os.environ['LASER'], 'test', 'changed.lsrk', '--target=native64'],
                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    Path(name+'.log').write_text(p.stdout)
    assert p.returncode and 'FAIL test_gc_cursor_' in p.stdout, (name, p.stdout[-240:])
    print('rejected',name,flush=True)
