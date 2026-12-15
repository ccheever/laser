"""Run the resource lists against the original directory observations."""
from pathlib import Path
import os
import subprocess
import sys

here = Path(__file__).resolve().parent
laser = os.environ['LASER']
sys.path.insert(0, str(here.parents[2]/'oracle/adapter'))
from owner import private_source

source = private_source(['world/vendor/game/store/base/listed_slot.lsrk'], 'world/list_owner.lsrk')
owner = (here.parents[1]/'list_owner.lsrk').read_text()
assert source.endswith(owner)
prefix = source.removesuffix(owner)
replay = (here/'owner_replay.lsrk').read_text()
wire = Path('../directory.bin').read_bytes()
assert len(wire) == 8072
Path('directory.bin').write_bytes(wire)
raw = ''.join('\\x%02x'%i for i in wire)
tests = replay + (here/'owner_tests.lsrk').read_text() + f'''
pub fn test_gc_list_trace() -> bool:
	facets no_gc, fuel
	return gc_list_replay(b"{raw}")==0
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
    'drop': ('return bases.push(GcResourceBase(list:, base:))','return true'),
    'id': ('GcResourceBase(list:, base:)', 'GcResourceBase(list: 0, base:)'),
    'base': ('GcResourceBase(list:, base:)', 'GcResourceBase(list:, base: 0)'),
    'start': ('in 0..<bases.len', 'in 1..<bases.len'),
    'row': ('bases.at(i)', 'bases.at(0)'),
    'match': ('row.list==list', 'row.list!=list'),
    'key': ('pair[0]=row.list', 'pair[0]=0'),
    'offset': ('as_u64(row.base)', 'as_u64(row.base)+1'),
    'index': ('list:, index:)', 'list:, index: 0)'),
    'absent': ('return 4294967296', 'return 4294967297'),
}
with Path('mutations.log').open('w') as log:
    for label, (old, new) in edits.items():
        assert owner.count(old)==1, (label,old)
        Path('changed.lsrk').write_text(prefix + owner.replace(old,new) + tests)
        p = subprocess.run([laser,'test','changed.lsrk','--target=native64'],
                           stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        Path(label+'.log').write_text(p.stdout)
        assert p.returncode and 'FAIL test_gc_list_' in p.stdout, (label,p.stdout[-240:])
        print('rejected', label, file=log, flush=True)
        print('rejected', label, flush=True)
