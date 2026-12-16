"""Check the retained table with the same histories as the packed replay."""
from pathlib import Path
import os
import subprocess
import sys

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here.parents[2]/'oracle/adapter'))
from owner import scratch_source
from fixture import with_limits

laser = os.environ['LASER']
source = scratch_source()
replay = (here/'owner_replay.lsrk').read_text()
wire = Path('trace.bin').read_bytes()
assert len(wire) == 9130
encoded = ''.join('\\x%02x'%i for i in wire)
tests = replay + f'''
pub fn test_gc_loan_histories() -> bool:
	facets no_gc, fuel
	return gc_loans_replay(b"{encoded}")==0
''' + (here/'owner_tests.lsrk').read_text()
Path('driver.lsrk').write_text(source + replay)
Path('tests.lsrk').write_text(with_limits(source) + tests)
with Path('tests.log').open('w') as log:
    subprocess.run([laser, 'test', 'tests.lsrk', '--target=native64'], stdout=log, check=True)
print(Path('tests.log').read_text(), end='', flush=True)
for target, args in [('native64', ['--emit-abi', 'abi', '--static-lib', 'libdriver.a']),
                     ('wasm32', ['-o', 'driver.wasm'])]:
    subprocess.run([laser, 'build', 'driver.lsrk', '--release', '--lean', '--target='+target, *args], check=True)
with Path('wasm.log').open('w') as log:
    subprocess.run(['node', here/'owner_wasm.mjs'], stdout=log, check=True)
print(Path('wasm.log').read_text(), end='', flush=True)

with Path('mutations.log').open('w') as log:
    subprocess.run([sys.executable, here.parent/'sweep.py', here/'owner_mutations.py', '--',
                    'driver.lsrk', 'tests.lsrk', 'trace.bin', here/'session.py',
                    here/'fixture.py', here/'limits.lsrk', here/'owner_replay.lsrk',
                    here/'owner_tests.lsrk'], stdout=log, check=True)
print(Path('mutations.log').read_text(), end='', flush=True)
