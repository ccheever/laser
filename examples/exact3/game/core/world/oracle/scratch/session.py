"""Check the retained table with the same histories as the packed replay."""
from pathlib import Path
import os
import subprocess
import sys

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here.parents[2]/'oracle/adapter'))
from owner import private_source
from fixture import with_limits

laser = os.environ['LASER']
source = private_source(['vendor/game/data/text.lsrk', 'world/scratch.lsrk', 'world/epochs.lsrk'],
                        'world/scratch_owner.lsrk')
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

edits = {
    'restart': ('if initialized: return false', 'if initialized: return true'),
    'initial': ('epoch=at', 'epoch=0'),
    'live': ('entries.at(i).live!=0', 'entries.at(i).live==0'),
    'advance': ('epoch=words[0]', 'epoch=0'),
    'gap': ('slot>entries.len', 'slot>=entries.len'),
    'size': ('loan.len<3', 'loan.len<4'),
    'busy': ('prior.live!=0', 'prior.live==0'),
    'invalidated': ('prior.last!=epoch', 'prior.last==epoch'),
    'repeat': (' or repeated', ' or false'),
    'next': ('let next=issued+1', 'let next=issued+2'),
    'retry': ('last: epoch-%1', 'last: epoch'),
    'publish': ('entries[slot]=row', 'entries[slot]=GcScratchEntry(last: 0, live: 0)'),
    'charge': ('if clear: clears+=1', 'if clear: clears+=2'),
    'ticket': ('loan[0]=next', 'loan[0]=0'),
    'clear': ('loan[1]=1', 'loan[1]=0'),
    'fresh': ('if fresh: loan[2]=1', 'if not fresh: loan[2]=1'),
    'stale': ('prior.live!=ticket', 'prior.live==ticket'),
    'success': ('if success: last=epoch', 'if not success: last=epoch'),
    'release': ('last:, live: 0', 'last:, live: 1'),
    'short': ('slots.len!=n', 'slots.len==n'),
    'key': ('slots[at]=as_u64(i)', 'slots[at]=as_u64(i)+1'),
    'saved': ('slots[at+1]=row.last', 'slots[at+1]=0'),
    'outstanding': ('slots[at+2]=row.live', 'slots[at+2]=0'),
    'payload': ('slots[at+5]=0', 'slots[at+5]=1'),
}
prefix, body = source.split('owner GcScratchLoans:')
with Path('mutations.log').open('w') as log:
    for label, (old, new) in edits.items():
        assert body.count(old)==1, (label,old)
        Path('changed.lsrk').write_text(with_limits(prefix+'owner GcScratchLoans:'+body.replace(old,new))+tests)
        p = subprocess.run([laser,'test','changed.lsrk','--target=native64'],
                           stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        Path(label+'.log').write_text(p.stdout)
        assert p.returncode and 'FAIL test_gc_loan_' in p.stdout, (label,p.stdout[-240:])
        print('rejected', label, file=log, flush=True)
        print('rejected', label, flush=True)
