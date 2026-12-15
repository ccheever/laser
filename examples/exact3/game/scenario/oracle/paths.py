"""Observe calls in a separate native build of the exact differential join."""
from pathlib import Path
import re

def observe(s,run,laser,suite,ev):
    sources={f:Path(f).read_text() for f in Path('modules').read_text().split() if not f.startswith('vendor/')}
    names={name:f for f,body in sources.items() for name in re.findall(r'^(?:pub )?fn (sc_\w+)\(',body,re.M)}
    tests=re.findall(r'^pub fn (test_sc_\w+)\(',suite.read_text(),re.M)
    abi=s/'probe_abi'
    run(laser,'build',suite,'--lean','--release','--emit-abi',abi)
    generated=(abi/'suite.c').read_text()
    functions=sorted(names)
    def instrument(m):
        if m[1] not in names: return m[0]
        return m[0]+'\n    scenario_hit['+str(functions.index(m[1]))+']=1;'
    code=re.sub(r'^(?:static )?uint32_t laser_(sc_\w+)\([^\n]*\) \{',instrument,generated,flags=re.M)
    assert code.count('scenario_hit[')==len(names)
    prefix='#include <stdio.h>\nstatic unsigned char scenario_hit['+str(len(names))+'];\n'
    main=['int main(void) {', '    bool ok;']
    for test in tests:
        main.append(f'    ok=false; if (laser_{test}(&ok) || !ok) return 1;')
    for i,name in enumerate(functions):
        main.append(f'    if (scenario_hit[{i}]) puts("{name}");')
    main.extend(['    return 0;', '}'])
    src=abi/'witness.c'
    src.write_text(prefix+code+'\n'+'\n'.join(main)+'\n')
    run('clang','-std=c11','-ffp-contract=off','-O0',src,'-lm','-o',s/'witness')
    seen=set(run(s/'witness').splitlines())
    missed=sorted(set(names)-seen)
    ev['function_coverage']=dict(tests=len(tests),entered={f:sorted(n for n in seen if names[n]==f) for f in sources},missed=missed)
    print('Native control entered',len(seen),'of',len(names),'scenario bodies. Unreached',missed,flush=True)
    assert not missed,missed
