import re
from pathlib import Path

# Mutate one production declaration at a time. Link just the transitive
# closure of the designated witnesses to keep the sanitizer builds small.
def reachable(src,tests):
    defs={}
    for part in re.split(r'(?m)(?=^(?:(?:pub )?(?:fn|record|sum)|const) )',src):
        m=re.match(r'(?:pub )?(?:fn|record|sum|const) (\w+)',part)
        if m:
            assert m[1] not in defs,m[1]
            defs[m[1]]=part.rstrip().removesuffix('@export_abi')
    todo=[tests]
    used=set()
    while todo:
        for name in set(re.findall(r'\b\w+\b',todo.pop())) & defs.keys() - used:
            used.add(name)
            todo.append(defs[name])
    return '\n'.join([body for name,body in defs.items() if name in used]+[tests])

def mutants(src,rows,replay):
    for line in Path('oracle/mutations.tsv').read_text().splitlines():
        tags,old,new=line.split('\t')
        assert src.count(old)==1,(old,src.count(old))
        chosen=[]
        for tag in tags.split(','):
            group,_,index=tag.partition(':')
            xs=[row for row in rows if row[0]==group]
            chosen.extend(xs if not index else [xs[int(index)]])
        code=reachable(src.replace(old,new,1),replay(chosen))
        yield old,code
