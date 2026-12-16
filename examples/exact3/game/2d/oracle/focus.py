"""Keep each vector test that can call the selected module, and its dependencies."""
import re

def focus(module, program):
    declarations=re.compile(r'^(?:@export_abi\n)?(?:pub )?fn (\w+)\(.*(?:\n[ \t].*)*',re.M)
    bodies={m[1]:m[0] for m in declarations.finditer(program)}
    constants=declarations.sub('',program)
    residue=re.sub(r'^(?:pub )?record (?:GM(?:Turn|Reduced|Fraction)|G2Held|G2Display|GDSip):(?:\n\t.*)+','',constants,flags=re.M)
    assert not re.search(r'^[ \t]+\S',residue,re.M)
    def calls(body):
        return set(re.findall(r'\b(\w+)\(',body)) & bodies.keys()
    needed={m[1] for m in declarations.finditer(module)}
    affected=needed.copy()
    while True:
        callers={name for name,body in bodies.items() if calls(body)&affected}
        if callers<=affected: break
        affected.update(callers)
    tests={k for k in affected if k.startswith('test_g2_')}
    assert tests
    needed.update(tests)
    while True:
        callees=set().union(*(calls(bodies[name]) for name in needed))
        if callees<=needed: break
        needed.update(callees)
    return constants+'\n'+'\n\n'.join(b for k,b in bodies.items() if k in needed)+'\n',len(tests)
