"""Refuse publication, retry and diagnostic edits."""
from pathlib import Path
import os
import subprocess

source = Path('tests.lsrk').read_text()
edits = {
    'empty': ('if strong==0: return invalid','if false: return invalid'),
    'weak': ('strong==1 and weak==0','strong==1'),
    'shared': ('if not unique: return 3','if not unique: return 2'),
    'reuse': ('if written:', 'if false:'),
    'mark': ('if unique: return 1','if unique: return 2'),
    'retry': ('if action!=3:', 'if action==3:'),
    'guard': ('action:, written: true, reason: 0', 'action:, written: false, reason: 0'),
    'refusal': ('if n==GD_NONE:', 'if false:'),
    'message': ("made this world's own above", "made this world's own below"),
    'rejected': ('action:, written:, reason: n', 'action:, written: false, reason: n'),
}
for name, (old, new) in edits.items():
    assert source.count(old) == 1, (name,old)
    Path('changed.lsrk').write_text(source.replace(old, new))
    p = subprocess.run([os.environ['LASER'], 'test', 'changed.lsrk', '--target=native64'],
                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    Path(name+'.log').write_text(p.stdout)
    assert p.returncode and 'FAIL test_gc_clone_' in p.stdout, (name, p.stdout[-240:])
    print('rejected',name,flush=True)
