"""Run the retained cell owner against the same Rust probes as the packed path."""
from pathlib import Path
import os
import subprocess
import sys

here = Path(__file__).resolve().parent
laser = os.environ['LASER']
sys.path.insert(0, str(here.parents[2]/'oracle/adapter'))
from owner import private_source

source = private_source(['world/writes.lsrk','world/cells.lsrk'], 'world/cell_owner.lsrk')
owner = (here.parents[1]/'cell_owner.lsrk').read_text()
assert source.endswith(owner)
prefix = source.removesuffix(owner)
world = here.parents[1]
parts = ('../types','../vendor/game/data/text','../vendor/game/data/digest','resources','access','hash_plan')
services = ''.join((world/(part+'.lsrk')).read_text() for part in parts)
replay = services + (here/'owner_replay.lsrk').read_text()
wire = Path('../requests.bin').read_bytes()
assert len(wire) == 1824
Path('requests.bin').write_bytes(wire)
raw = ''.join('\\x%02x'%i for i in wire)
tests = replay + (here/'owner_tests.lsrk').read_text() + f'''
pub fn test_gc_cell_trace() -> bool:
	facets no_gc, fuel
	return gc_cell_replay(b"{raw}")==0
'''
Path('driver.lsrk').write_text(source + replay)
Path('tests.lsrk').write_text(source + tests)
with Path('tests.log').open('w') as log:
    subprocess.run([laser, 'test', 'tests.lsrk', '--target=native64'], stdout=log, check=True)
print(Path('tests.log').read_text(), end='', flush=True)
for target, args in [('native64', ['--emit-abi', 'abi', '--static-lib', 'libdriver.a']),
                     ('wasm32', ['-o', 'driver.wasm'])]:
    subprocess.run([laser, 'build', 'driver.lsrk', '--release', '--lean', '--target='+target, *args], check=True)
with Path('wasm.log').open('w') as log:
    subprocess.run(['node', here/'owner_wasm.mjs'], stdout=log, check=True)
print(Path('wasm.log').read_text(), end='', flush=True)

edits = {
    'initial': ('revision: 0, present: false', 'revision: 1, present: false'),
    'unset': ('present: false, known: false', 'present: true, known: false'),
    'start': ('gc_cell_set(revision:,', 'gc_cell_set(revision: 0,'),
    'present': ('revision:, present:, known:', 'revision:, present: false, known:'),
    'known': ('present:, known:, digest:', 'present:, known: false, digest:'),
    'digest': ('known:, digest:)', 'known:, digest: 0)'),
    'range': ('slot>=cells.len: return 2', 'slot>=cells.len: return 0'),
    'release': ('present:, first:)', 'present:, first: false)'),
    'revision': ('edit cell:, revision:,', 'edit cell:, revision: 0,'),
    'publish': ('cells[slot]=cell', 'cells[0]=cell'),
    'pending': ('if pending: return 1', 'if pending: return 0'),
    'cache': ('cell: row, digest:)', 'cell: row, digest: 0)'),
    'short': ('words.len<4', 'words.len<5'),
    'stamp': ('words[0]=row.revision', 'words[0]=0'),
    'memo': ('if row.known:', 'if not row.known:'),
    'value': ('words[2]=row.digest', 'words[2]=0'),
    'tag': ('words[3]=as_u64(row.tag)', 'words[3]=0'),
}
with Path('mutations.log').open('w') as log:
    for label, (old, new) in edits.items():
        assert owner.count(old)==1, (label,old)
        Path('changed.lsrk').write_text(prefix + owner.replace(old,new) + tests)
        p = subprocess.run([laser,'test','changed.lsrk','--target=native64'],
                           stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        Path(label+'.log').write_text(p.stdout)
        assert p.returncode and 'FAIL test_gc_cell' in p.stdout, (label,p.stdout[-240:])
        print('rejected', label, file=log, flush=True)
        print('rejected', label, flush=True)
