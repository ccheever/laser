"""One independent mutant per function copy, each with a fresh regression entry."""
import re
from pathlib import Path

def mutations(suite):
    pattern=r'^(?:pub )?fn (\w+)\([^\n]*\n(?:\t[^\n]*\n)+'
    functions={m[1]:m[0] for m in re.finditer(pattern,suite,re.M)}
    mutants=[]
    names=[]
    covered=set()
    for i,line in enumerate(Path('oracle/mutations').read_text().splitlines()):
        spec,before,after=line.split('|')
        function,test=spec.split()
        name='gw_'+function
        original=functions[name]
        mutant=f'mutant_{function}_{i}'
        entry='test_'+mutant
        assert before in original,line
        mutants.append(original.replace(before,after,1).replace(name,mutant,1))
        case=functions['test_'+test]
        assert name+'(' in case,line
        mutants.append(case.replace('test_'+test,entry).replace(name+'(',mutant+'('))
        names.append(entry)
        covered.add(name)
    missing={f for f in functions if f.startswith('gw_')}-covered
    assert not missing,missing
    return '\n'.join(mutants),names

def refuse(run,work,laser,src,suite):
    code,names=mutations(suite)
    (work/'negative.lsrk').write_text(src+code)
    log=run(laser,'test','negative.lsrk',fail=True)
    (work/'negative.log').write_text(log)
    missing=set(names)-set(re.findall('FAIL (test_mutant_\\w+):',log))
    if missing:
        print(log[-800:])
        raise RuntimeError(sorted(missing))
    print(len(names),'independent mutations refused')
    return len(names)
