"""Refuse stale, conflicting and lost guards."""
from pathlib import Path
import os
import subprocess

edits = {
    'duplicate': ('clash=not gs_shape_disjoint', 'clash=gs_shape_disjoint'),
    'row': ('clash=incoming.row==held.row', 'clash=incoming.row!=held.row'),
    'probe': ('clash=response==2', 'clash=response==1'),
    'read': ('incoming.mutable!=0 or held.mutable!=0', 'incoming.mutable!=0 or held.mutable==0'),
    'reuse': ('let ticket=tickets[0]+1', 'let ticket=as_u64(1)'),
    'ticket': ('tickets[loan.slot+1]!=loan.ticket', 'tickets[loan.slot+1]==loan.ticket'),
    'limit': ('tickets[0]==18446744073709551615', 'tickets[0]!=18446744073709551615'),
    'range': ('entity.index>=column.len/2', 'entity.index>=(column.len/2)-1'),
    'generation': ('column[entity.index*2]!=entity.generation', 'column[entity.index*2]==entity.generation'),
    'write': ('if h.mutable==0: return false', 'if h.mutable==1: return false'),
    'publish': ('column[loan.row*2+1]=value', 'column[loan.row*2+1]=0'),
    'release': ('tickets[loan.slot+1]=0', 'tickets[loan.slot+1]=1'),
    'serial': ('status: 0, slot:, ticket:, row:', 'status: 0, slot:, ticket: 0, row:'),
    'denied': ('(result>>32)==1: return gc_guard_refused(2)', '(result>>32)==1: return gc_guard_refused(1)'),
    'missing': ('if loan.status!=0 or loan.ticket==0:', 'if loan.status==0 or loan.ticket==0:'),
    'capacity': ('stack[0]>=tickets.len-1', 'stack[0]>=tickets.len-2'),
}
text = Path('guard-tests.lsrk').read_text()
for name, (old, new) in edits.items():
    assert text.count(old) == 1, (name, old)
    f = Path(f'edit_{name}.lsrk')
    f.write_text(text.replace(old, new))
    p = subprocess.run([os.environ['LASER'], 'test', str(f), '--target=native64'],
                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    f.with_suffix('.log').write_text(p.stdout)
    if p.returncode == 0 or 'FAIL test_gc_' not in p.stdout:
        raise SystemExit(f'Surviving or invalid edit {name}\n{p.stdout[:350]}')
    f.unlink()
    print('rejected', name, flush=True)
