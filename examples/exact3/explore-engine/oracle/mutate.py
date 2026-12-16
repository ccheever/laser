"""Replay individual, localized edits. Keep the dependency chain of every
selected test plus all constants and records. Always run the unedited
combined module first in the main driver.
"""
from pathlib import Path
import json
import re

def source(raw, vectors, row):
    old, new, *prefix = row.split('\t')
    old,new=(s.replace(r'\n','\n').replace(r'\t','\t') for s in (old,new))
    assert raw.count(old)==1 and old!=new,(old,raw.count(old))
    text=select(raw.replace(old,new),vectors,prefix)
    assert new in text,new
    return text

def select(raw,vectors,prefix):
    if raw:
        # A selected subgraph can omit consumers of an imported type.
        raw=Path('fields.lsrk').read_text()+'\n'+re.sub(r'(?m)^from "fields.lsrk" import .*$', '',raw)
    data=raw+'\n'+vectors
    parts=re.split(r'(?m)(?=^(?:(?:pub )?fn |const |sum |(?:pub )?record ))',data.replace('@export_abi\n',''))
    funcs={}
    declarations=[]
    for part in parts:
        m=re.match(r'(?:pub )?fn (\w+)\(',part)
        if m:funcs[m[1]]=part
        else:declarations.append(part)
    include={name for name in funcs if any(name.startswith('test_ee_'+p) for p in prefix)}
    assert include,prefix
    todo=list(include)
    while todo:
        for called in re.findall(r'\b(\w+)\(',funcs[todo.pop()]):
            if called in funcs and called not in include:
                todo.append(called)
                include.add(called)
    text='\n'.join(declarations+[v for k,v in funcs.items() if k in include])
    return text

def run_all(laser,work,raw,vectors,execute):
    mutant=work/'mutant.lsrk'
    results=[]
    for row in Path('oracle/mutations.tsv').read_text().splitlines():
        mutant.write_text(source(raw,vectors,row))
        result=json.loads(execute(laser,'test',mutant,'--json',refuse=True))
        assert result['failed']>0 and [e['status'] for e in result['entries']]==['complete'],row
        results.append(row.split('\t')[:2]+[result['failed']])
        print('refused',row.split('\t')[0],flush=True)
    return results
