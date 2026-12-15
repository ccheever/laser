"""Run the retained directory against the real registration and staging calls."""
from pathlib import Path
import os
import subprocess

here = Path(__file__).resolve().parent
laser = os.environ['LASER']
owner = (here.parents[1]/'column_owner.lsrk').read_text()
replay = (here/'owner_replay.lsrk').read_text()
wire = Path('../columns.bin').read_bytes()
assert len(wire) == 13856
Path('columns.bin').write_bytes(wire)
raw = ''.join('\\x%02x'%i for i in wire)
tests = replay + f'''
pub fn test_gc_directory_trace() -> bool:
	facets no_gc, fuel
	return gc_columns_replay(b"{raw}")==0
'''
Path('driver.lsrk').write_text(owner + replay)
Path('tests.lsrk').write_text(owner + tests)
with Path('tests.log').open('w') as log:
    subprocess.run([laser, 'test', 'tests.lsrk', '--target=native64'], stdout=log, check=True)
print(Path('tests.log').read_text(), end='', flush=True)
for target, args in [('native64', ['--emit-abi', 'abi', '--static-lib', 'libdriver.a']),
                     ('wasm32', ['-o', 'driver.wasm'])]:
    subprocess.run([laser, 'build', 'driver.lsrk', '--release', '--lean', '--target='+target, *args], check=True)
with Path('wasm.log').open('w') as log:
    subprocess.run(['node', here/'wasm.mjs'], stdout=log, check=True)
print(Path('wasm.log').read_text(), end='', flush=True)

edits = {
    'slot_limit': ('slot==4294967295', 'slot==4294967294'),
    'first': ('if entries.len>0:', 'if entries.len>1:'),
    'order': ('id<=last.id', 'id==last.id'),
    'duplicate': ('id<=last.id', 'id<last.id'),
    'id': ('GcSavedColumn(id:,', 'GcSavedColumn(id: 0,'),
    'slot': ('slot:, game:', 'slot: 0, game:'),
    'writer': ('game:))', 'game: true))'),
    'start': ('lo: u32=0', 'lo: u32=1'),
    'stop': ('if lo>=hi:', 'if lo<=hi:'),
    'smaller': ('row.id<id', 'row.id<=id'),
    'larger': ('row.id>id', 'row.id>=id'),
    'right': ('lo=mid+1', 'lo=mid+2'),
    'left': ('hi=mid', 'hi=0'),
    'engine': ('if not row.game', 'if row.game'),
    'found': ('return row.slot', 'return 0'),
    'missing': ('\n\t\treturn 4294967295', '\n\t\treturn 0'),
}
with Path('mutations.log').open('w') as log:
    for label, (old, new) in edits.items():
        assert owner.count(old)==1, (label,old)
        Path('changed.lsrk').write_text(owner.replace(old,new) + tests)
        p = subprocess.run([laser,'test','changed.lsrk','--target=native64'],
                           stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        Path(label+'.log').write_text(p.stdout)
        assert p.returncode and 'FAIL test_gc_directory_' in p.stdout, (label,p.stdout[-240:])
        print('rejected', label, file=log, flush=True)
        print('rejected', label, flush=True)
