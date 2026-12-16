"""Run isolated mutants in one executable. Each has a private copy of the
changed function and every caller between it and its vector check."""
import re
from pathlib import Path

def mutants(run,work,laser,src,checks,tests):
    code=src+checks
    declarations=list(re.finditer(r'^(?:pub )?fn (\w+)\(',code,re.M))
    bodies={}
    for decl in declarations:
        body=code[decl.start():]
        end=re.search(r'\n[^\s]',body)
        bodies[decl[1]]=body[:end.start()+1] if end else body
    def names(s): return set(re.findall(r'\b(g2_\w+)\(',s))
    seeds=Path(__file__).with_name('mutations.tsv').read_text().splitlines()
    refused=[]
    for base in reversed(range(0,len(seeds),16)):
        program=code
        cases=[]
        for i,line in enumerate(seeds[base:base+16],base):
            label,old,new=line.split('\t')
            old,new=[s.replace(r'\n','\n').replace(r'\t','\t') for s in (old,new)]
            assert src.count(old)==1,old
            changed,=[k for k,b in bodies.items() if old in b and k.startswith('g2_') and not k.startswith('g2_check')]
            prefix=f'mut{i}_'
            affected={changed}
            def copy(name):
                nonlocal program
                body=bodies[name]
                for child in names(body)-{name}:
                    if child in bodies and child not in copied: copy(child)
                if name==changed or names(body)&affected:
                    affected.add(name)
                    if name==changed: body=body.replace(old,new)
                    program+='\n'+rename(body)
                copied.add(name)
            def rename(body):
                return re.sub(r'\bg2_\w+\b',lambda m: prefix+m[0] if m[0] in affected else m[0],body)
            copied=set()
            entry='g2_check_'+label
            copy(entry)
            assert entry in affected,old
            test='test_g2_'+prefix
            program+=rename(tests[label]).replace('test_g2_',test)
            cases.append((test,old))
        name=f'seeds{base}.lsrk'
        (work/name).write_text(program)
        log=run(laser,'test',name,negative=True)
        for test,old in cases:
            failures=[l for l in log.splitlines() if 'FAIL '+test in l and 'pilot=Ok(0)' in l]
            if not failures: raise SystemExit('mutant survived or trapped: '+old)
            refused.append(old)
    return refused

def colour_overflow(run,work,laser,src):
    """M4 has no wrong scalar answer. Its only difference is a checked trap."""
    old='y*%as_u64(aw)+%as_u64(x)'
    assert src.count(old)==1
    test=Path(__file__).with_name('colour_wrap.lsrk').read_text()
    changed=src.replace(old,'y*as_u64(aw)+as_u64(x)')
    (work/'offset.lsrk').write_text(changed+'\n'+test)
    log=run(laser,'test','offset.lsrk',negative=True)
    failure,=[s for s in log.splitlines() if 'FAIL test_g2_colour_wrap:' in s]
    assert 'Trap(Overflow' in failure and '18446744073709551616' in failure,failure
    for arm in ('arm1','arm2'):
        assert arm+'=`test_g2_colour_wrap 2 0`' in failure,failure
    return dict(edit=old,test='test_g2_colour_wrap',observed=failure.strip())
