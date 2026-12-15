"""Refuse ownership, page boundaries, counters and observer edits."""
from pathlib import Path
import os
import subprocess

edits = {
    'rows': ('rows!=64 and rows!=512', 'rows!=64 or rows!=512'),
    'short': ('memory.len-n*20<pages', 'memory.len-n*20<=pages'),
    'double': ('if c.held or c.rows==0:', 'if c.rows==0:'),
    'restore': ('if not c.held: return false\n\tlet pages=', 'if c.held: return false\n\tlet pages='),
    'bank': ('(memory[i]&1)<<1', '(memory[i]&1)<<2'),
    'pinned': ('(memory[i]>>1)&1', '(memory[i]>>2)&1'),
    'release': ('c.held=false', 'c.held=true'),
    'reset': ('c.copies=0', 'c.copies=1'),
    'capture': ('if captured: bank=', 'if not captured: bank='),
    'index': ('row>=c.n or lane>=10', 'row>=c.n or lane>=9'),
    'lane': ('row*10+lane]=word', 'row*10+0]=word'),
    'detach': ('bank=bank^1', 'bank=bank^0'),
    'span': ('let count=length*10', 'let count=length*9'),
    'touch': ('c.writes+=1', 'c.writes+=2'),
    'pieces': ('(row%c.rows)/64', '(row%c.rows)/65'),
    'once': ('(flags&mask)==0', '(flags&mask)!=0'),
    'width': ('width=40', 'width=44'),
    'sparse': ('slots=row/c.rows+1', 'slots=row/c.rows'),
    'amplification': ('advisory=1', 'advisory=0'),
    'mover': ('var row: u32=7\n\t\t\t\twhile', 'var row: u32=6\n\t\t\t\twhile'),
}
text = Path('tests.lsrk').read_text()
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
