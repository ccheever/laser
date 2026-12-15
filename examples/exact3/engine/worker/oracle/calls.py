"""Count entry into the emitted K definitions, including internal calls."""
import os
from pathlib import Path
import re
import shutil


def build(work, run):
    src=(work/'abi/worker.c').read_text()
    # 0..30 are worker operations. 32..36 are the dispatch stages.
    markers={'step':'l_1.len ? l_1.ptr[0] : 31', 'dispatch':'32 + l_0',
             'effect':'37', 'empty':'l_0.len == 5 ? 38 : 42', 'invalid_capacity':'39',
             'capacity':'l_0 ? 40 : 41'}
    for name, expr in markers.items():
        pattern=r'^uint32_t laser_ew_'+name+r'\([^\n]*\) \{$'
        src,n=re.subn(pattern,lambda m:m[0]+'\n    ew_enter('+expr+');',src,flags=re.M)
        assert n==1, name
    out=work/'counted'
    out.mkdir(exist_ok=True)
    (out/'counted.c').write_text(Path('oracle/calls.h').read_text()+'\n'+src)
    run('clang','-std=c11','-O3','-fno-strict-aliasing','-ffp-contract=off','-fno-fast-math',
        '-I',work/'abi','-c',out/'counted.c','-o',out/'counted.o')
    (out/'libworker.a').unlink(missing_ok=True)
    run('ar','rcs',out/'libworker.a',out/'counted.o')
    return out


def directory(work, name):
    d=work/name
    if d.exists():
        shutil.rmtree(d)
    d.mkdir()
    os.environ['EW_CALLS']=str(d)


def read(work, name):
    mask=0
    for path in (work/name).iterdir():
        for word in path.read_text().splitlines():
            mask |= int(word)
    return [i for i in range(64) if mask & (1<<i)]


def missing(ids):
    return sorted(set(range(31)).union(range(32,43)).difference(ids))


def same_answers(base):
    # Negative control only. These replacements deliberately duplicate
    # correct results. No observer in the Rust adapter can credit them.
    replacements={
        '(s.step(request(28)).1[0] != 0).then(|| s.url.as_ref().unwrap().clone())':'s.url.clone()',
        'k::ew_dispatch(stage, answer).unwrap()': '''match (stage, answer) {
            (0,0) => 44, (0,_) => 43, (1,1) => 42, (2,0) => 16,
            (3,0) => 41, (4,0) => 17, _ => 45,
        }''',
        'k::ew_effect(effect, u32::try_from(take[0]).unwrap()).unwrap()':
            'match (effect,take[0]) { (0,0)=>2, (5,_)=>0, _=>effect+1 }',
        'k::ew_empty(&mut fields).unwrap()':'{ fields.fill(0); 0u32 }',
        'k::ew_invalid_capacity(&mut fix).unwrap()':
            '{ fix[..32].copy_from_slice(b"supply a positive queue capacity"); 32u32 }',
        'if state.step(init).0 != 0 {':'if capacity == 0 || state.step(init).0 != 0 {',
    }
    for expr, substitute in replacements.items():
        assert base.count(expr)==1, expr
        base=base.replace(expr,substitute)
    return base
