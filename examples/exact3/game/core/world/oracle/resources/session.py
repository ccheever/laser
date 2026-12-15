"""Run the retained resource guards against the original seeded Counter test."""
from pathlib import Path
import os
import subprocess
import sys

here = Path(__file__).resolve().parent
laser = os.environ['LASER']
sys.path.insert(0, str(here.parents[2]/'oracle/adapter'))
from owner import private_source

source = private_source(['world/access.lsrk'], 'world/guard_owner.lsrk')
owner = (here.parents[1]/'guard_owner.lsrk').read_text()
assert source.endswith(owner)
prefix = source.removesuffix(owner)
replay = (here/'owner_replay.lsrk').read_text()
wire = Path('../resources/seeded_resource_transactions.bin').read_bytes()
assert len(wire) == 46656
Path('trace.bin').write_bytes(wire)
raw = ''.join('\\x%02x'%i for i in wire)
tests = replay + (here/'owner_tests.lsrk').read_text() + f'''
pub fn test_gc_guard_trace() -> bool:
	facets no_gc
	return gc_guard_replay(b"{raw}")==0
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
    'publish': ('return rows.push(GcGuardSlot(holds: 0, content:))', 'return true'),
    'initial': ('holds: 0, content:', 'holds: 1, content:'),
    'seal': ('holds: 0, content:', 'holds: 0, content: false'),
    'bounds': ('rows.len: return 6', 'rows.len: return 0'),
    'holds': ('holds: row.holds, write:, frozen:', 'holds: 0, write:, frozen:'),
    'writer': ('write:, frozen:,', 'write: false, frozen:,'),
    'frozen': ('frozen:, content:', 'frozen: false, content:'),
    'available': ('available:, present:', 'available: true, present:'),
    'present': ('available:, present:', 'available:, present: true'),
    'acquire': ('if result.status==0:', 'if result.status!=0:'),
    'status': ('return result.status', 'return 0'),
    'release': ('rows.len: return false', 'rows.len: return true'),
    'direction': ('row.holds, write:)', 'row.holds, write: false)'),
    'stale': ('if result.status!=0: return false', 'if result.status!=0: return true'),
    'return': ('\n\t\trows[slot]=GcGuardSlot(holds: result.holds,', '\n\t\trows[slot]=GcGuardSlot(holds: 0,'),
}
with Path('mutations.log').open('w') as log:
    for label, (old, new) in edits.items():
        assert owner.count(old)==1, (label,old)
        Path('changed.lsrk').write_text(prefix + owner.replace(old,new) + tests)
        p = subprocess.run([laser,'test','changed.lsrk','--target=native64'],
                           stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        Path(label+'.log').write_text(p.stdout)
        assert p.returncode and 'FAIL test_gc_guard_' in p.stdout, (label,p.stdout[-240:])
        print('rejected', label, file=log, flush=True)
        print('rejected', label, flush=True)
