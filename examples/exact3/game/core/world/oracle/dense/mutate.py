"""Refuse each edit at a hash comparison, never at compilation or a trap."""
import os
from pathlib import Path
import subprocess

edits = {
    'first': ('i%11==5', 'i%11==4'),
    'optional': ('i%7!=3', 'i%7!=2'),
    'empty': ('i>=512 and i<1024', 'i>=513 and i<1024'),
    'order': ('let index=as_u32((as_u64(tick)*13)', 'let index=as_u32((as_u64(tick)*11)'),
    'recycle': ('tick%37==36', 'tick%37==35'),
    'fresh': ('rows[at+3]=7', 'rows[at+3]=8'),
    'generation': ('s.tail=as_u64(value)', 's.tail=as_u64(value+%1)'),
    'reuse': ('if next==GS_NONE: rows[p]=0', 'if true: rows[p]=0'),
    'run': ('for i in 0..<count:', 'for i in 0..<count-1:'),
    'count': ('rows[p+3]*%31', 'rows[p+3]*%30'),
    'heat': ('value>>7', 'value>>8'),
    'step': ('2654435761','2654435760'),
    'spin': ('angle*gc_twin_number(1+i%4)', 'angle*gc_twin_number(1+i%3)'),
    'turn': ('q_mul(a: spin, b: q)', 'q_mul(a: q, b: spin)'),
    'unit': ('gc_twins_math_q_normalize(turn)', 'turn'),
    'translation': ('delta: f32=0.25', 'delta: f32=0.5'),
    'args': ('word: 10)', 'word: 11)'),
    'clock': ('word: as_u64(tick))', 'word: as_u64(tick)+1)'),
    'seed': ('s=gc_twin_word(v: s, word: 5)', 's=gc_twin_word(v: s, word: 6)'),
    'pending': ('v: pending, word: 0', 'v: pending, word: 1'),
    'omit': ('if root==0: return v', 'if root!=0: return v'),
    'allocator': ('b"exact.alive"', 'b"exact.dead"'),
    'endian': ('rows[sp+0], hi: rows[sp+1]', 'rows[sp+1], hi: rows[sp+0]'),
    'schema': ('3826938011233857971', '3826938011233857970'),
    'fold': ('(digest^hash)*%0x100000001b3', '(digest^hash)*%0x100000001b1'),
    'layouts': ('layout: last, ticks:, start: b', 'layout: two, ticks:, start: b'),
    'zero': ('start: 0xcbf29ce484222325', 'start: 0xcbf29ce484222324'),
}
driver = Path('driver.lsrk').read_text()
for name, (old, new) in edits.items():
    assert driver.count(old) == 1, (name, old)
    path = Path('mutant.lsrk')
    path.write_text(driver.replace(old, new))
    p = subprocess.run([os.environ['LASER'], 'build', str(path), '--lean', '--release',
                        '--target=wasm32', '-o', 'mutant.wasm'],
                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    if p.returncode:
        raise SystemExit(f'Invalid edit {name}\n{p.stdout[:350]}')
    p = subprocess.run(['node', str(Path(__file__).with_name('wasm.mjs')), 'mutant.wasm'], timeout=30,
                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    Path(f'dense-{name}.log').write_text(p.stdout)
    if p.returncode == 0 or not ('first wrong tick' in p.stdout or 'digest for' in p.stdout):
        raise SystemExit(f'Surviving or invalid edit {name}\n{p.stdout[:450]}')
    print('rejected', name, flush=True)
