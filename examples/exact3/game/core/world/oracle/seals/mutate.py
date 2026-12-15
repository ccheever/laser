"""Refuse incorrect sealed reads, writes, payloads and reasons."""
from pathlib import Path
import os
import subprocess

source = Path('tests.lsrk').read_text()
owner = (Path(__file__).parents[2]/'seals.lsrk').read_text()
assert source.count(owner)==1
edits = {
    'range': ('operation>2','operation>3'),
    'read': ('if operation==2:' + chr(10) + chr(9)*2 + 'if known:', 'if operation==1:' + chr(10) + chr(9)*2 + 'if known:'),
    'known': ('if known:', 'if not known:'),
    'digest': ('status: 0, digest:,', 'status: 0, digest: 0,'),
    'content': ('if not content:', 'if content:'),
    'space': ('text.len<128', 'text.len<127'),
    'owned': ('var status: u32=2','var status: u32=1'),
    'missing': ('sealed content has a digest', 'sealed content has no digest'),
    'decoded': ('else if operation==1:', 'else if operation==0:'),
    'static': ('status=1','status=2'),
    'guard': ('content uses its initialiser', 'content uses an initialiser'),
    'registered': ('if not registered:', 'if registered:'),
    'callback': ('content initialisers', 'content initialiser'),
    'named': ('status=3','status=2'),
    'prefix': ('the content resource', 'the resource'),
    'suffix': ('remove its', 'remove the'),
    'length': ('written: n)', 'written: 0)'),
}
for name, (old, new) in edits.items():
    assert owner.count(old) == 1, (name,old)
    Path('changed.lsrk').write_text(source.replace(owner, owner.replace(old, new)))
    p = subprocess.run([os.environ['LASER'], 'test', 'changed.lsrk', '--target=native64'],
                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    Path(name+'.log').write_text(p.stdout)
    assert p.returncode and 'FAIL test_gc_seal_' in p.stdout, (name, p.stdout[-240:])
    print('rejected',name,flush=True)
