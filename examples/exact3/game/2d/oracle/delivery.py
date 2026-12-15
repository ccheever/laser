"""Run actual delivery panics separately from debug message panics."""
import re,shutil,struct
from pathlib import Path

def delivery(run,work,crate,flags):
    tests=(crate/'tests/unit/refusal.rs').read_text()
    src=(crate/'src/refusal.rs').read_text()
    cases=dict(re.findall(r'\|\| (\w+)\(([^()]*)\)',tests))
    assert len(cases)==tests.split('let cases = [',1)[1].count('data(') and cases
    decl=re.findall(r'^    (\w+)\((.*?)\) = "E(\d+)": ',src,re.M)
    assert len(decl)==src.count(' = "E') and decl and cases.keys()<={d[0] for d in decl}
    calls=[]
    for i,(name,types,code) in enumerate(decl):
        args=cases.get(name)
        if args is None:
            args=', '.join({'u16':'65535','u32':str(512+j),'usize':'usize::MAX','i32':'-19','f32':'-0.0',"&'static str":f'"arg{j}"'}[t.split(': ')[1]] for j,t in enumerate(types.split(', ') if types else []))
        calls.append(f'capture({i},||refusal::{name}({args}));')
    (work/'delivery.rs').write_text(Path(__file__).with_name('delivery.rs').read_text().replace('// calls','\n'.join(calls)))
    args=['rustc','--edition=2021','--cfg','exact_2d_delivery_refusals',*flags]
    run(*args,'delivery.rs','-o','delivery')
    output=run('./delivery').splitlines()
    rows=[r for r in output if r.startswith("delivery ")]
    raw=[r.split()[1:] for r in output if r.startswith("args ")]
    assert len(rows)==len(raw)==len(decl)
    shutil.copytree(crate/'tests/unit',work/'tests/unit')
    path=work/'src/refusal.rs'
    (work/'debug.rs').write_text(Path(__file__).with_name('debug.rs').read_text().replace('// calls','\n'.join(calls)))
    debug=['rustc','--edition=2021','-C','debug-assertions=yes',*flags,'debug.rs','-o','sentences']
    run(*debug)
    messages=run('./sentences')
    assert len(messages.splitlines())==len(decl)
    for args0,line in zip(raw,messages.splitlines()):
        i,msg=line.split(' ',1)
        assert i==args0[0]
        end=2+2*int(args0[1])
        window=bytes(map(int,args0[end+1:]))
        assert len(window)==int(args0[end])
        data=window+msg.encode()
        data+=bytes(-len(data)%4)
        rows.append('message '+' '.join(args0[:end+1]+[str(len(msg.encode()))]+[str(w) for w, in struct.iter_unpack('<I',data)]))
    from adapter.refusal import patch
    path.write_text(patch(src))
    run(*debug,'--cfg','adapted','--extern','g2_native=libg2_native.rlib')
    assert run('./sentences')==messages
    (work/'delivery_test.rs').write_text('extern crate g2_native as g2;\n#[path="src/refusal.rs"] mod refusal;\n')
    counts=[]
    for seed in [[],['--cfg','exact_2d_seed_refusal']]:
        run(*args,'--extern','g2_native=libg2_native.rlib','--test','delivery_test.rs',*seed,'-o','delivery_test')
        output=run('./delivery_test')
        passed=int(re.search(r'test result: ok. (\d+) passed; 0 failed',output)[1])
        assert passed>0
        counts.append(passed)
    path.write_text(src)
    return "\n".join(rows)+"\n",dict(sentences=len(messages.splitlines()),unmodified_test=counts[0],
        seeded_test=counts[1],calls=len(raw),harvested=len(cases))
