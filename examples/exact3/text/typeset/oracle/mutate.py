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
]
bad=[]
for n,(a,b) in enumerate(edits,1):
    if len(sys.argv)>1 and n<int(sys.argv[1]):continue
    assert a in source,a
    (d/'mutant.lsrk').write_text(source.replace(a,b))
    with (d/f'mutant-{n}.log').open('w') as log:
        subprocess.run([os.environ['LASER'],'build','mutant.lsrk','--target=wasm32','--release','--lean','-o','mutant.wasm'],stdout=log,stderr=log,check=True)
        r=subprocess.run(['node',root/'wasm.cjs','mutant.wasm'],stdout=log,stderr=log,timeout=20)
    if r.returncode==0 or 'Error: laser_test_typeset_' not in (d/f'mutant-{n}.log').read_text():
        bad.append(n)
        print('survived',n,a,flush=True)
    else:
        print('rejected',n,flush=True)
assert not bad,bad
