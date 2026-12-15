"""A compiler rejection never counts as a killed behavior mutation."""
import os
from pathlib import Path
import subprocess

edits = {
    'epoch': ('slots[0]+=1', 'slots[0]+=2'),
    'exhaustion': ('if slots[0]==GC_SCRATCH_MAX:', 'if slots[0]!=GC_SCRATCH_MAX:'),
    'busy': ('status: 1, slot:)', 'status: 2, slot:)'),
    'slot_limit': ('status: 2, slot:)', 'status: 1, slot:)'),
    'ticket_limit': ('if slots[2]==GC_SCRATCH_MAX:', 'if slots[2]!=GC_SCRATCH_MAX:'),
    'clear_limit': ('clear and slots[3]==GC_SCRATCH_MAX', 'clear and slots[3]!=GC_SCRATCH_MAX'),
    'nested': ('if slots[gc_scratch_at(i)+2]!=0:', 'if false:'),
    'retry': ('slots[at+1]=epoch-%1', 'slots[at+1]=epoch'),
    'ticket': ('+2]==ticket', '+2]!=ticket'),
    'stale_loan': ('let ticket=slots[2]+1', 'let ticket=as_u64(1)'),
    'retained': ('if used>=slots[at+4]: slots[at+4]=used+1', 'if used>=slots[at+4]: slots[at+4]=used'),
    'repeat': ('!=epoch or repeated','!=epoch or false'),
    'fresh': ('fresh: clear and fresh', 'fresh: false'),
    'charges': ('slots[3]+=1','slots[3]+=0'),
    'proof_open': ('kept!=loaded or kept!=opened', 'kept!=loaded'),
    'proof_load': ('kept!=loaded or kept!=opened', 'kept!=opened'),
    'used': ('keys[count]=slots[at]', 'keys[count]=0'),
    'size': ('store.len<GC_WORLD_HEAD', 'store.len<=GC_WORLD_HEAD'),
    'column': ('column!=GC_WORLD_TRANSFORM', 'column==GC_WORLD_TRANSFORM'),
    'count': ('if k>=count:', 'if k>count:'),
    'duplicate': ('if occupied:', 'if not occupied:'),
    'short': ('if bytes.len<40:', 'if bytes.len<39:'),
    'end': ('at: bytes.len, column:', 'at: 0, column:'),
    'long': ('if bytes.len>40:', 'if bytes.len>41:'),
    'trailing': ('at: 40, column:', 'at: 39, column:'),
    'closed': ('status: GC_STAGE_CLOSED,', 'status: GC_STAGE_OK,'),
    'stale': ('alive and stored==expected', 'alive and stored!=expected'),
    'generation': ('next+=1', 'next+=0'),
    'retire': ('store[5]=pool.retired','store[5]=0'),
    'ordinal': ('store[at+1]=index','store[at+1]=k'),
    'read': ('bytes.read_u32_le(i*4)', 'bytes.read_u32_le(0)'),
    'present': ('store[at+2]=1','store[at+2]=0'),
    'copy': ('store[dst+3+j]=word','store[dst+3+j]=0'),
    'reopen': ('if store[3]!=0: return false\n\tlet layout=', 'if store[3]==0: return false\n\tlet layout='),
    'capacity': ('plan.count>layout.capacity-store[1]', 'plan.count>=layout.capacity-store[1]'),
    'skip_holes': ('count: n, skip: false', 'count: n, skip: true'),
    'reserve': ('n>layout.break_limit-store[4]', 'n>=layout.break_limit-store[4]'),
    'publish': ('store[0]+=n', 'store[0]+=0'),
    'cancel': ('store[3]=0\n\treturn true', 'store[3]=1\n\treturn true'),
    'remove': ('store[3]!=0 or not gc_world_alive', 'false or not gc_world_alive'),
    'breaks': ('store[4]+=n', 'store[4]+=0'),
    'release': ('store[4]=0\n\treturn true', 'store[4]=1\n\treturn true'),
    'immutable': ('store[3]!=0 or store[4]>=', 'false or store[4]>='),
    'abort': ('let released=gc_staging_cancel(edit store:)', 'let released=false'),
}
text = Path('tests.lsrk').read_text()
for name, (old, new) in edits.items():
    assert text.count(old) == 1, (name, old)
    f = Path(f'mut_{name}.lsrk')
    f.write_text(text.replace(old, new))
    p = subprocess.run([os.environ['LASER'], 'test', str(f), '--target=native64'],
                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    f.with_suffix('.log').write_text(p.stdout)
    if p.returncode == 0 or 'FAIL test_gc_' not in p.stdout:
        raise SystemExit(f'Surviving or invalid mutation {name}\n{p.stdout[:350]}')
    f.unlink()
    print('rejected', name, flush=True)
