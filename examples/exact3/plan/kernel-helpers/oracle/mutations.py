import re
from pathlib import Path

# Mutate one production declaration at a time. Link just the transitive
# closure of the designated witnesses to keep the sanitizer builds small.
def declarations(src):
    defs={}
    for part in re.split(r'(?m)(?=^(?:(?:pub )?(?:fn|record|sum)|const) )',src):
        m=re.match(r'(?:pub )?(?:fn|record|sum|const) (\w+)',part)
        if m:
            assert m[1] not in defs,m[1]
            defs[m[1]]=part.rstrip().removesuffix('@export_abi')
    return defs

def reachable(src,tests):
    defs=declarations(src)
    todo=[tests]
    used=set()
    while todo:
        for name in set(re.findall(r'\b\w+\b',todo.pop())) & defs.keys() - used:
            used.add(name)
            todo.append(defs[name])
    return '\n'.join([body for name,body in defs.items() if name in used]+[tests])

def private(n):
    # A private test by number, for a refusal Rust's types cannot express.
    tests=declarations(Path('oracle/private.lsrk').read_text())
    return tests['test_kh_private_'+n]

def cases(src,rows,replay,path='oracle/mutations.tsv'):
    # A written \n or \t in a pattern stands for a newline or a tab.
    for line in Path(path).read_text().splitlines():
        tags,old,new=(x.replace('\\n','\n').replace('\\t','\t') for x in line.split('\t'))
        assert src.count(old)==1,(old,src.count(old))
        chosen=[]
        extra=[]
        for tag in tags.split(','):
            group,_,index=tag.partition(':')
            if group=='private':
                extra.append(private(index))
                continue
            xs=[row for row in rows if row[0]==group]
            chosen.extend(xs if not index else [xs[int(index)]])
        yield old,new,'\n'.join([replay(chosen)]+extra)

def mutants(src,rows,replay,path='oracle/mutations.tsv'):
    for old,new,tests in cases(src,rows,replay,path):
        yield old,reachable(src.replace(old,new,1),tests)

def batches(src,rows,replay):
    # Share unchanged declarations between mutants. Copy and namespace
    # every affected caller, up to and including the exported witness.
    defs=declarations(src)
    callers={}
    for name,body in defs.items():
        for dep in set(re.findall(r'\b\w+\b',body)) & defs.keys():
            callers.setdefault(dep,set()).add(name)
    pending=[]
    labels=[]
    for i,(old,new,tests) in enumerate(cases(src,rows,replay)):
        changed,=[name for name,body in defs.items() if old in body]
        todo=[changed]
        copied=set()
        while todo:
            name=todo.pop()
            if name in copied: continue
            copied.add(name)
            todo.extend(callers.get(name,()))
        prefix='fault'+str(i)+'_'
        rename=re.compile(r'\b('+'|'.join(copied)+r')\b')
        def local(s):
            return rename.sub(lambda m:prefix+m[0],s)
        tests=local(tests).replace('test_kh_', 'test_kh_'+prefix)
        assert prefix+changed in tests or any(prefix+name in tests for name in copied),old
        modified='\n'.join(local(body.replace(old,new,1)) for name,body in defs.items() if name in copied)
        pending.append(reachable(modified,tests))
        labels.append((i,old))
        if len(labels)==40:
            yield labels,reachable(src,'\n'.join(pending))
            pending,labels=[],[]
    if labels: yield labels,reachable(src,'\n'.join(pending))
