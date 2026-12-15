"""Refuse edits only through a failing replay or loan assertion."""
from pathlib import Path
import os
import subprocess

source = Path('page_tests.lsrk').read_text()
edits = {
    'ticket': ('if not gc_guard_live(stack:, tickets:, loan:): return 0', 'if false: return 0'),
    'read': ('if hold.mutable==0: return 0', 'if hold.mutable!=0: return 0'),
    'query': ('if hold.row==GS_NONE:\n', 'if hold.row!=GS_NONE:\n'),
    'component': ('src: name)', 'src: writer)'),
    'writer': ('src: writer)', 'src: reader)'),
    'reader': ('src: reader)', 'src: writer)'),
    'operation': ('cannot be read by pages', 'cannot be read in pages'),
    'next': ('end the write first', 'end the query first'),
    'room': ('required>as_u64(dst.len)', 'required>=as_u64(dst.len)'),
    'short': ('as_u64(reader.len)+87', 'as_u64(reader.len)+86'),
}
for name, (old, new) in edits.items():
    assert source.count(old) == 1, (name,old)
    Path('changed.lsrk').write_text(source.replace(old, new))
    p = subprocess.run([os.environ['LASER'], 'test', 'changed.lsrk', '--target=native64'],
                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    Path(name+'.log').write_text(p.stdout)
    assert p.returncode and 'FAIL test_gc_page_' in p.stdout, (name, p.stdout[-240:])
    print('rejected',name,flush=True)
