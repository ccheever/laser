"""Generate Rust argument conversions from the shared syntax declaration order."""
from pathlib import Path
import re


def document(adapter):
    schema=(adapter.parents[2]/'vendor/contract/syntax/shared.lsrk').read_text()
    needed={24,36,38,48,55,56,57,58,59,78,79,80,81}
    impls=[]
    for kind,ty,key,block in re.findall(r'^(sum|record) Cs(\w+):  // type (\d+)\n((?:  .*\n)+)',schema,re.M):
        if int(key) not in needed:
            continue
        if kind=='record':
            cases=[('Self',[s.strip().split(':')[0] for s in block.splitlines()],True)]
        else:
            cases=[]
            for line in block.splitlines():
                tag,_,sig=line.strip().partition('  // ')
                args=[field.split()[0] for field in sig.split(', ')] if sig else []
                cases.append(('Self::'+tag,args,bool(args and args[0]!='arg0')))
        unit=not any(args for _,args,_ in cases)
        arms=[]
        for i,(name,args,named) in enumerate(cases):
            left,right=('{','}') if named else ('(',')')
            pattern=name+(left+','.join(args)+right if args else '')
            if unit:
                value=f'tasks.push(Task::Scalar({i}))'
            else:
                children=''.join(f'tasks.push(Task::Child({arg}));' for arg in reversed(args))
                value='{tasks.push(Task::Row('+key+','+str(i)+','+str(len(args))+'));'+children+'}'
            arms.append(pattern+'=>'+value)
        impls.append("impl Put for "+ty+" { fn queue<'a>(&'a self,tasks:&mut Vec<Task<'a>>) {match self {"
                     +',\n'.join(arms)+'}}}')
    assert len(impls)==len(needed)
    return '\nmod collection_document {\n'+(adapter/'document.rs').read_text()+'\n'+'\n'.join(impls)+'\n}\n'
