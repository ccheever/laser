"""Refuse live tag, revision, memo and early drop mistakes."""
from pathlib import Path
import os
import subprocess

source = Path('tests.lsrk').read_text()
owner = (Path(__file__).parents[2]/'cells.lsrk').read_text()
assert source.count(owner)==1
edits = {
    'initial': ('var tag: u8=0', 'var tag: u8=1'),
    'presence': ('if present: tag=1', 'if not present: tag=1'),
    'revision': ('revision: stamp.revision', 'revision: 0'),
    'miss': ('known: stamp.known', 'known: true'),
    'digest': ('digest: stamp.digest', 'digest: 0'),
    'fault': ('first:, occupied:', 'first: false, occupied:'),
    'prior': ('occupied: cell.tag!=0', 'occupied: present'),
    'next': ('revision: plan.revision', 'revision: cell.revision'),
    'swap': ('if plan.pending:', 'if not plan.pending:'),
    'publish': ('cell.tag=next.tag', 'cell.tag=1'),
    'pause': ('return true', 'return false'),
    'resume': ('cell=next', 'cell.tag=next.tag'),
    'commit': ('return false', 'return true'),
    'known': ('next.known=true', 'next.known=false'),
    'cache': ('next.digest=digest', 'next.digest=0'),
}
for name, (old, new) in edits.items():
    assert owner.count(old) == 1, (name,old)
    Path('changed.lsrk').write_text(source.replace(owner, owner.replace(old, new)))
    p = subprocess.run([os.environ['LASER'], 'test', 'changed.lsrk', '--target=native64'],
                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    Path(name+'.log').write_text(p.stdout)
    assert p.returncode and 'FAIL test_gc_cell_' in p.stdout, (name, p.stdout[-240:])
    print('rejected',name,flush=True)
