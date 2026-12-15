"""One refusal per guard and one mutation for each state transition."""
import os
from pathlib import Path
import subprocess

edits = {
    'rate': ('return one/hz', 'return one'),
    'tick': ('GcTick(value: tick)', 'GcTick(value: 0)'),
    'order': ('if hooks[at]!=0:', 'if hooks[at]==0:'),
    'wait': ('not b.taken or b.waiting', 'not b.taken'),
    'result': ('not b.taken or not b.waiting', 'not b.taken'),
    'restore_gate': ('b.frozen=b.previous', 'b.frozen=false'),
    'panic': ('b.failure=failure', 'b.failure=0'),
    'unwind': ('b.taken=false', 'b.taken=true'),
    'generation': ('pool[at+1]==as_u64(generation)', 'pool[at+1]!=as_u64(generation)'),
    'retire': ('pool[at+1]<4294967295', 'pool[at+1]<=4294967295'),
    'capacity': ('if row==0: return false', 'if row==0: return true'),
    'overflow': ('if pool[at]==18446744073709551615:', 'if pool[at]==0:'),
    'exclusive': ('if s.writer!=0: return false', 'if s.writer!=0: return true'),
    'hold': ('pool[at]+=1','pool[at]+=0'),
    'drop': ('pool[at]-=1\n\treturn true','pool[at]-=0\n\treturn true'),
    'restore': ('s.row=saved.row', 's.row=0'),
    'immutable': ('s.content!=content', 's.content==content'),
    'frozen': ('if write and frozen:', 'if false and frozen:'),
    'content': ('if write and s.content:', 'if false and s.content:'),
    'conflict': ('write and s.readers!=0', 'write and s.readers==0'),
    'empty': ('if s.row==0: return gc_resource_refusal(1)', 'if s.row==0: return gc_resource_refusal(2)'),
    'serial': ('s.serial==18446744073709551615', 's.serial==0'),
    'admission': ('if loans[i]==0:', 'if loans[i]!=0:'),
    'ticket': ('loans[loan.position]==loan.ticket', 'loans[loan.position]!=loan.ticket'),
    'acquire': ('s.written=false','s.written=true'),
    'consume': ('s.writer=0','s.writer=1'),
    'cow': ('if pool[at]>1:', 'if pool[at]>2:'),
    'full': ('if fresh==0: return false', 'if fresh==0: return true'),
    'mark': ('s.written=true','s.written=false'),
    'invalid': ('s.cached=false','s.cached=true'),
    'digest': ('gd_hash_bytes(v: gd_hasher(), data: bytes, rounds: 1)', 'gd_hash_bytes(v: gd_hasher(), data: bytes, rounds: 2)'),
    'flag': ('wire[0]=1','wire[0]=0'),
    'width': ('n=5\n\tlet digest=gc_resource_digest', 'n=4\n\tlet digest=gc_resource_digest'),
    'sealed': ('(cached or s.content)', '(cached and s.content)'),
}
text = Path('res_tests.lsrk').read_text()
failed = []
for name, (old, new) in edits.items():
    assert text.count(old) == 1, (name, old)
    f = Path(f'res_{name}.lsrk')
    f.write_text(text.replace(old, new))
    p = subprocess.run([os.environ['LASER'], 'test', str(f), '--target=native64'],
                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    f.with_suffix('.log').write_text(p.stdout)
    if p.returncode == 0 or 'FAIL test_gc_' not in p.stdout:
        failed.append(name)
        print(f'Surviving or invalid mutation {name}\n{p.stdout[:350]}', flush=True)
    else:
        f.unlink()
        print('rejected', name, flush=True)
if failed:
    raise SystemExit(f'Surviving or invalid mutations {failed}')
