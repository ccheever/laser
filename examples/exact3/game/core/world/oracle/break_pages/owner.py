"""Match the retained page to the very same drain trace as the packed page."""
from pathlib import Path
import os
import subprocess
import sys

here = Path(__file__).resolve().parent
world = here.parents[1]
sys.path.insert(0, str(world.parent/'oracle'))
from imports import provider

laser = os.environ['LASER']
Path('fields.lsrk').write_text(provider(['GcEntity']))
owner = (world/'break_owner.lsrk').read_text()
replay = (here/'owner_replay.lsrk').read_text()
Path('driver.lsrk').write_text(owner + replay)
wire = Path('../requests.bin').read_bytes()
assert len(wire) == 8328
Path('requests.bin').write_bytes(wire)
raw = ''.join('\\x%02x'%i for i in wire)
tests = replay + f'''
pub fn test_gc_break_owner_trace() -> bool:
	facets no_gc, fuel
	return gc_break_pages_replay(b"{raw}")==0
'''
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
    'discard': ('if drained:\n\t\t\trows.clear()', 'if not drained:\n\t\t\trows.clear()'),
    'reopen': ('drained=false', 'drained=true'),
    'limit': ('rows.len>=256', 'rows.len>=255'),
    'index': ('GcEntity(index:,', 'GcEntity(index: 0,'),
    'generation': ('generation:))', 'generation: 0))'),
    'again': ('if drained: rows.clear()', 'if not drained: rows.clear()'),
    'publish': ('drained=true', 'drained=false'),
    'count': ('return rows.len', 'return 0'),
    'early': ('if not drained or', 'if drained or'),
    'end': ('ordinal>=rows.len', 'ordinal+1>=rows.len'),
    'short': ('result.len<2', 'result.len<=2'),
    'offset': ('rows.at(ordinal)', 'rows.at(0)'),
    'first': ('result[0]=entity.index', 'result[0]=entity.generation'),
    'second': ('result[1]=entity.generation', 'result[1]=entity.index'),
    'success': ('return true', 'return false'),
}
with Path('mutations.log').open('w') as log:
    for label, (old, new) in edits.items():
        assert owner.count(old) == 1, (label, old)
        Path('changed.lsrk').write_text(owner.replace(old,new) + tests)
        p = subprocess.run([laser, 'test', 'changed.lsrk', '--target=native64'],
                           stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        Path(label+'.log').write_text(p.stdout)
        assert p.returncode and 'FAIL test_gc_break_owner_' in p.stdout, (label, p.stdout[-240:])
        print('rejected', label, file=log, flush=True)
        print('rejected', label, flush=True)
