"""Run actual delivery panics separately from debug message panics."""
import re,shutil
from pathlib import Path

def delivery(run,work,crate,flags):
    tests=(crate/'tests/unit/refusal.rs').read_text()
    src=(crate/'src/refusal.rs').read_text()
    cases=dict(re.findall(r'\|\| (\w+)\(([^()]*)\)',tests))
    assert len(cases)==15
    decl=re.findall(r'^    (\w+)\((.*?)\) = "E(\d+)": ',src,re.M)
    assert len(decl)==38
    calls=[]
    for i,(name,types,code) in enumerate(decl):
        args=cases.get(name)
        if args is None:
            args=', '.join({'u16':'65535','u32':str(512+j),'usize':'usize::MAX','i32':'-19','f32':'-0.0',"&'static str":f'"arg{j}"'}[t.split(': ')[1]] for j,t in enumerate(types.split(', ') if types else []))
        calls.append(f'capture({i},||refusal::{name}({args}));')
    (work/'delivery.rs').write_text(Path(__file__).with_name('delivery.rs').read_text().replace('// calls','\n'.join(calls)))
    args=['rustc','--edition=2021','--cfg','exact_2d_delivery_refusals',*flags]
    run(*args,'delivery.rs','-o','delivery')
    rows=run('./delivery')
    assert len(rows.splitlines())==38
    shutil.copytree(crate/'tests/unit',work/'tests/unit')
    path=work/'src/refusal.rs'
    text=src.replace('raise($code, vec!', 'deliver(stringify!($name), vec!')
    assert text!=src
    path.write_text(text+Path(__file__).with_name('adapter').joinpath('refusal.rs').read_text())
    (work/'delivery_test.rs').write_text('extern crate g2_native as g2;\n#[path="src/refusal.rs"] mod refusal;\n')
    for seed in [[],['--cfg','exact_2d_seed_refusal']]:
        run(*args,'--extern','g2_native=libg2_native.rlib','--test','delivery_test.rs',*seed,'-o','delivery_test')
        assert '1 passed; 0 failed' in run('./delivery_test')
    path.write_text(src)
    return rows
