"""Only count a mutation when the built Wasm test returns false."""
import os, pathlib, subprocess, sys

root=pathlib.Path(__file__).resolve().parent
d=pathlib.Path.cwd()
source=(d/'replay.lsrk').read_text()
edits=[(f'code: {n}, number:', 'code: 0, number:') for n in range(1,26)]
edits += [
    ('delta>2.0 or delta< -2.0','delta>=2.0 or delta<= -2.0'),
    ('if typeset_orders(c:): one_way=false','if typeset_orders(c:): one_way=true'),
    ('let removed=ch==32','let removed=ch==31'),
    ('if before>previous: pen=', 'if before>count: pen='),
    ('s.budget=0xffffffff','s.budget=1'),
    ('s.prepared=state.prepared','s.prepared=0'),
    ('s.indent=f64_to_i32_sat(i32_to_f64(width)*x)','s.indent=width'),
    ('s.indent=f64_to_i32_sat(x*64.0)','s.indent=f64_to_i32_sat(x)'),
    ('if pending:', 'if not pending:'),
    ('s.exclusions=exclusions','s.exclusions=0'),
    ('slots[s.count]=id','slots[s.count]=1'),
    ('s.pending=id','s.pending=0'),
    ('s.action=TYPESET_PUBLISH','s.action=TYPESET_DISCARD'),
    ('action: TYPESET_OPEN,','action: TYPESET_READ,'),
    ('if failure==2:', 'if failure==4:'),
    ('reason: solver)', 'reason: 1)'),
    ('if state.shaper==0:', 'if state.shaper!=0:'),
    ('s.indent=indent\n\ts.action=TYPESET_CREATE_JOB\n\treturn s','s.indent=0\n\ts.action=TYPESET_CREATE_JOB\n\treturn s'),
    ('if s.action==TYPESET_REFUSED: return s','if s.action==TYPESET_IDLE: return s'),
    ('if pos!=text.len:', 'if pos==text.len:'),
    ('if reason!=0: return typeset_rest(reason:)', 'if reason!=0: return typeset_rest(reason: 0)'),
    ('and not style.hanging', 'and style.hanging'),
    ('and not style.each_line', 'and style.each_line'),
    ('style.bits&0x7fffffff', 'style.bits&0xffffffff'),
    ('s.action=TYPESET_STORE', 's.action=TYPESET_PUBLISH'),
    ('or s.pending==0:', ':'),
    # Independent audit T1–4, T7–12, T14–17, T19–20.
    ('if v>2147483647: return 2147483647','if v>2147483647: return as_i32(v)'),
    ('c==0x2060','c==0x2061'),
    ('c<=159','c<159'),
    ('c>=0xfb1d','c>=0xfb1e'),
    ('as_i32(v[l+5])>as_i32(v[l+6])','v[l+5]>v[l+6]'),
    (' or state.action==TYPESET_POLL:', ':'),
    ('kind>3','kind>4'),
    ('glyphs>work.len/3','glyphs>work.len'),
    ('if l!=size:', 'if l>size:'),
    ('v[l+9]==0 and v[l+8]==0','v[l+8]==0'),
    ('s.shaper==0 or settings==0','s.shaper==0 and settings==0'),
    ('state.action!=TYPESET_CREATE_JOB or handle==0','handle==0'),
    ('if state.action!=TYPESET_POLL:', 'if state.action==99:'),
    ('and not (c>=0x2066','and not (c>=0x2067'),
    ('let either=i<leading and v[1]!=0','let either=false'),
    ('kind==0 and typeset_visible','(kind==0 or kind==5) and typeset_visible'),
    ('ranges>work.len/3','ranges>work.len'),
    ('work[2*n+a]<work[2*n+b]','work[2*n+a]>work[2*n+b]'),
    ('if v[0]<2: return 0','if v[0]<4: return 0'),
    ('v.len%2!=0 or v.len<8','v.len<8'),
    ('if state.action!=TYPESET_PREPARE:', 'if state.action==99:'),
    ('if handle==0: s.action=TYPESET_INVALID','if handle==77: s.action=TYPESET_INVALID'),
    ('state.action!=TYPESET_CREATE_JOB or handle==0','state.action!=TYPESET_CREATE_JOB'),
    ('if s.job==0 or (s.action!=TYPESET_IDLE', 'if s.job==0 and (s.action!=TYPESET_IDLE'),
    ('if s.prepared==0 or settings==0','if settings==0'),
    ('if s.action!=TYPESET_RESOLVE:', 'if s.action==99:'),
    ('if not ok: return typeset_reject','if ok: return typeset_reject'),
    ('else if s.action!=TYPESET_READ:', 'else if s.action==99:'),
    ('wide: v[0]>=2','wide: false'),
    ('if v< -2147483648: return -2147483648','if v< -2147483648: return as_i32(v)'),
    ('v[i+4]==0xffffffff and (i>=blank or (ch==32 and i==leading))', 'false'),
    ('i>=blank or (ch==32 and i==leading)', 'i>=blank'),
    ('i>=blank or (ch==32 and i==leading)', 'ch==32 and i==leading'),
    ('return typeset_at(code: 28,', 'return typeset_at(code: 26,'),
    # Round 3. Change each half of the pen tolerance independently.
    ('if v[i+3]==1: hard=true', 'if v[i+3]==1 and i>first: hard=true'),
    ('source<source_end', 'source+1<source_end'),
    ('delta< -2.0', 'delta<= -2.0'),
    ('extent>as_u64(size-l)', 'extent>as_u64(size-l)+5'),
    ('delta>2.0', 'delta>=2.0'),
    ('return typeset_rest(reason: failure)', 'return typeset_rest(reason: 0)'),
    ('state.action!=TYPESET_OPEN', 'state.action==TYPESET_OPEN'),
]
print("planned",len(edits),flush=True)
def trial(item):
    n,(a,b)=item
    assert a in source,a
    unit=d/f'mutant{n}.lsrk'
    wasm=unit.with_suffix('.wasm')
    unit.write_text(source.replace(a,b))
    log_path=d/f'mutant-{n}.log'
    with log_path.open('w') as log:
        subprocess.run([os.environ['LASER'],'build',unit.name,'--target=wasm32','--dev','--lean','-o',wasm.name],stdout=log,stderr=log,check=True)
        r=subprocess.run(['node',root/'wasm.cjs',wasm],stdout=log,stderr=log,timeout=20)
    unit.unlink()
    wasm.unlink()
    return n, r.returncode!=0 and 'Error: laser_test_typeset_' in log_path.read_text()

for start in range(0,len(edits),40):
    for item in enumerate(edits[start:start+40],start+1):
        n, refused = trial(item)
        assert refused, (n, edits[n-1])
        print('rejected', n, 'replay', flush=True)
