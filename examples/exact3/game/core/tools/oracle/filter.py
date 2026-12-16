"""Restrict a mutation replay to reachable declarations for one subject."""
import re


def select(source,subject):
    groups={'clip':['clip'],'order':['order'],'why':['awake','why'],'warn':['warning','tie','streak'],
            'watch':['watch','restore'],'diff':['diff','save'],'text':['warning','tie','diff','save'],'rows':['rows'],'value':['diff','save'],'view':['watch','warning','rows']}
    blocks=re.split(r'(?m)(?=^(?:pub )?(?:fn|const|record|sum) \w+)',source)
    decl={}
    for s in blocks[1:]:
        key=re.match(r'(?:pub )?(?:fn|const|record|sum) (\w+)',s)[1]
        assert key not in decl,key
        decl[key]=s.replace('@export_abi\n','')
    names={n for n in decl if any(n.startswith('test_gc_tools_'+q) for q in groups[subject])}
    assert names,subject
    todo=list(names)
    while todo:
        key=todo.pop()
        for w in re.findall(r'\b\w+\b',decl[key]):
            if w in decl and w not in names:
                names.add(w)
                todo.append(w)
    return '\n'.join(s for n,s in decl.items() if n in names)
