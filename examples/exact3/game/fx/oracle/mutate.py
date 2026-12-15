"""Clone each edited function and its transitive callers under distinct names.

Each mutant runs the original vector replay. A passing unmodified replay
followed by a false answer from the changed copy is a kill. No compiler
diagnostic counts. Wasm lets us inspect each result individually.
"""
import re
from pathlib import Path

def mutants(src, cases):
    fn=r'(?m)^(?:pub )?fn (\w+)\('
    funcs={m[1]:src[m.start():m.end()+1+re.search(r'\n(?=\S)|\Z',src[m.end()+1:]).start()] for m in re.finditer(fn,src)}
    for index,line in enumerate(cases):
        a,b,test=line.split('\t')
        scope=None
        if '::' in a:
            scope,a=a.split('::',1)
        prefix=f'fx_mut{index}_'
        needed={test}
        for k,v in reversed(list(funcs.items())):
            if k in needed: needed.update(re.findall(r'\b(\w+)\(',v))
        hits=[k for k,v in funcs.items() if (scope is None or k==scope) and a in v and k.startswith('fx_') and k in needed]
        assert len(hits)==1,(a,hits)
        names=set(hits)
        result=[]
        for k,v in funcs.items():
            if k not in needed: continue
            if k==hits[0]:
                v=v.replace(a,b,1)
            elif not names.intersection(re.findall(r'\b(\w+)\(',v)): continue
            names.add(k)
            v=re.sub(r'\b(\w+)\(',lambda m:(prefix if m[1] in names else '')+m[0],v)
            if k==test: v='@export_abi\n'+v
            result.append(v)
        assert test in names,(a,test)
        yield prefix+test,'\n'.join(result)

def run_all(run,laser,root,work,src,section):
    cases=Path('oracle/mutations.tsv').read_text().splitlines()
    section['rejected']=[]
    for at in range(0,len(cases),24):
        chunk=cases[at:at+24]
        parts=list(mutants(src,chunk))
        (work/'mut.lsrk').write_text(src+'\n'+'\n'.join(v for k,v in parts))
        run(laser,'build','mut.lsrk','--lean','--release','--target=wasm32','-o','mut.wasm')
        output=run('node',root/'oracle/mutate.mjs',*[k for k,v in parts])
        assert len(output.splitlines())==len(parts)
        for case,verdict in zip(chunk,output.splitlines()):
            if verdict!='false':
                print('survived',case,verdict,flush=True)
            else:
                section['rejected'].append(case.split('\t')[0])
    section['mutations']=len(section['rejected'])
    assert section['mutations']==len(cases)
