"""Reject owner faults on the fixed scratch histories and limit tests."""
from pathlib import Path
import os
import subprocess

from fixture import with_limits

laser = os.environ['LASER']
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
driver = Path('driver.lsrk').read_text()
replay = Path(__file__).with_name('owner_replay.lsrk').read_text()
assert replay and driver.endswith(replay)
source = driver[:-len(replay)]
original = Path('tests.lsrk').read_text()
control = with_limits(source)
assert original.startswith(control)
tests = original[len(control):]
prefix, body = source.split('owner GcScratchLoans:')
for label, (old, new) in edits.items():
    assert body.count(old)==1, (label,old)
    Path('changed.lsrk').write_text(with_limits(prefix+'owner GcScratchLoans:'+body.replace(old,new))+tests)
    p = subprocess.run([laser,'test','changed.lsrk','--target=native64'],
                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    Path(label+'.log').write_text(p.stdout)
    assert p.returncode and 'FAIL test_gc_loan_' in p.stdout, (label,p.stdout[-240:])
    print('rejected', label, flush=True)
