"""Join exact reachable K declarations for a file's focused Wasm replay."""
import re,sys
from pathlib import Path

def focused(source,extra,directory=Path(".")):
    imports=re.findall(r'^from .+$',source,re.M)
    blocks={}
    for m in re.finditer(r'^(?:@export_abi\n)?(?:pub )?(?:fn|record|const|sum) (\w+)\b[^\n]*(?:\n[ \t]+[^\n]*)*',source,re.M):
        assert m[1] not in blocks,m[1]
        blocks[m[1]]=m[0]
    needed=set(re.findall(r'\w+',extra))
    todo=list(needed.intersection(blocks))
    while todo:
        keys=set(re.findall(r'\w+',blocks[todo.pop()]))-needed
        needed.update(keys)
        todo.extend(keys.intersection(blocks))
    # The compiler also needs the types in the signatures of selected
    # imports and in the fields of those shared records.
    dependencies={}
    for line in imports:
        path,names=line.split(' import ')
        module=(directory/path.split('"')[1]).read_text()
        for name in names.split(', '):
            signature=re.search(r'(?m)^pub (fn|record|sum|const) '+name+r'\b.*',module)
            if signature is None:continue
            value=signature[0]
            if signature[1] in ('record','sum'):
                value+=re.match(r'(?:\n[ \t]+[^\n]*)*',module[signature.end():])[0]
            dependencies[name]=set(re.findall(r'\b[A-Z]\w+',value))
    todo=list(needed.intersection(dependencies))
    while todo:
        keys=dependencies[todo.pop()]-needed
        needed.update(keys)
        todo.extend(keys.intersection(dependencies))
    headers=[]
    for line in imports:
        path,names=line.split(' import ')
        used=[n for n in names.split(', ') if n in needed]
        if used:headers.append(path+' import '+', '.join(used))
    return '\n'.join(headers)+'\n\n'+'\n\n'.join(b for k,b in blocks.items() if k in needed)+'\n'+extra

if __name__=='__main__':
    source='\n'.join(Path(file).read_text() for file in Path('sources.txt').read_text().splitlines())
    tests=Path(sys.argv[1]).read_text()
    if 'test_cli_fe_history_budget(' in tests:
        from history_budget import limited
        tests=limited(source)+'\n'+tests
    Path('trial.lsrk').write_text(focused(source,tests) if len(sys.argv)==2 else source+'\n'+tests)
