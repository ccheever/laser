"""Refuse attribution changes only at the K test assertion."""
import os
from pathlib import Path
import subprocess

source = Path('attribution_test.lsrk').read_text()
edits = {
    'reset': ('fresh[1]=0', 'fresh[1]=live[1]'),
    'leak': ('game[2]+=s\n', 'game[2]+=0\n'),
    'off_by_one': ('GcScratchMismatch(tick:, failed:, count:)', 'GcScratchMismatch(tick: tick+1, failed:, count:)'),
    'culprit_only': ('if slots[at+1]==slots[0]:', 'if slots[at+1]==slots[0] and slots[at]!=1:'),
    'key_order': ('keys[count]=slots[at]', 'keys[1-count]=slots[at]'),
    'name': ('from_at=split', 'from_at=split-1'),
    'join': ('src: b"\\x22, \\x22"', 'src: b"\\x22 \\x22"'),
    'display': ('changes the hash at tick ', 'changes a hash at tick '),
}
for name, (old, new) in edits.items():
    assert source.count(old) == 1, (name, old)
    Path('changed.lsrk').write_text(source.replace(old, new))
    p = subprocess.run([os.environ['LASER'], 'test', 'changed.lsrk', '--target=native64'],
                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    Path(name+'.log').write_text(p.stdout)
    assert p.returncode and 'FAIL test_gc_ignored_attribution' in p.stdout, (name, p.stdout[-240:])
    print('rejected', name, flush=True)
