"""Use the native session's exact K entry for the portable replay."""
from pathlib import Path
import os
import subprocess
import sys

here = Path(__file__).resolve().parent
world = here.parents[1]
sys.path.insert(0, str(world.parent/'oracle/adapter'))
from owner import stage_source
from fixture import with_budget

laser = os.environ['LASER']
source = stage_source()
owner = (world/'stage_owner.lsrk').read_text()
assert source.endswith(owner)
prefix = source.removesuffix(owner)
replay = (here/'owner_replay.lsrk').read_text()
Path('driver.lsrk').write_text(source + replay)
wire = Path('../requests.bin').read_bytes()
assert len(wire) == 4241
Path('requests.bin').write_bytes(wire)
raw = ''.join('\\x%02x'%i for i in wire)
tests = replay + f'''
pub fn test_gc_stage_owner_trace() -> bool:
	facets no_gc, fuel
	return gc_stage_keys_replay(b"{raw}")==0
'''
Path('tests.lsrk').write_text(prefix + with_budget(owner) + tests)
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
    'bounds': ('k>=count:', 'k>count:'),
    'admit_word': ('k/64\n\t\tvar cell', 'k/128\n\t\tvar cell'),
    'stale': ('word<occupied.len', 'false'),
    'admit_bit': ('k%64, edit text:', 'k%32, edit text:'),
    'reason': ('return plan.reason', 'return 0'),
    'short': ('if plan.words==0', 'if plan.words!=0'),
    'growth': ('if word>=occupied.len:', 'if word>occupied.len:'),
    'initial': ('occupied.push(0)', 'occupied.push(1)'),
    'exhaustion': ('push(0): return 4294967295', 'push(0): return 4294967294'),
    'allocate': ('if not occupied.push', 'if occupied.push'),
    'finish_word': ('k/64\n\t\tif k>=count', 'k/128\n\t\tif k>=count'),
    'finish_bound': ('k>=count or', 'k>count or'),
    'finish_bit': ('k%64, decoded:', 'k%32, decoded:'),
    'decode': ('decoded:):', 'decoded: true):'),
    'publish': ('occupied[word]=cell[0]', 'occupied[word]=0'),
    'success': ('return true', 'return false'),
}
with Path('mutations.log').open('w') as log:
    for label, (old, new) in edits.items():
        assert owner.count(old) == 1, (label,old)
        Path('changed.lsrk').write_text(prefix + with_budget(owner.replace(old,new)) + tests)
        p = subprocess.run([laser,'test','changed.lsrk','--target=native64'],
                           stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        Path(label+'.log').write_text(p.stdout)
        assert p.returncode and 'FAIL test_gc_stage_owner_' in p.stdout, (label,p.stdout[-240:])
        print('rejected', label, file=log, flush=True)
        print('rejected', label, flush=True)
