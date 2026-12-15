"""Prune functions outside the transitive call graph of selected K tests."""
import re

definition = re.compile(r'^(?:@export_abi\n)?(?:pub )?(?:fn|record|const|sum) (\w+)', re.M)

def items(text):
    matches = list(definition.finditer(text))
    for i,m in enumerate(matches):
        stop = matches[i+1].start() if i+1<len(matches) else len(text)
        yield m[1], text[m.start():stop]

def reachable(code):
    deps = {k: set(re.findall(r'\b\w+\b', re.sub(r'b"(?:\\.|[^"\\])*"','',v))) & code.keys() for k,v in code.items()}
    def closure(names):
        live=set(names)
        todo=list(names)
        while todo:
            key=todo.pop()
            todo.extend(deps[key]-live)
            live.update(deps[key])
        return live

    return closure

def faults(body, raw, prefix, lines):
    # Each test gets an independent copy of the affected call path. Unmodified
    # leaf helpers (including large Unicode tables) are safe to share.
    code=dict(items(body+'\n'+raw.expandtabs(2)))
    live=reachable(code)
    start=body.index('fn '+prefix+'_end(')
    shared=set()
    copies=[]
    cases={}
    for i,line in enumerate(lines):
        key,old,new=line.split('\t')
        # Qualify an ambiguous guard by the function that contains it.
        key,_,scope=key.partition(':')
        offset=body.index('fn '+scope+'(',start) if scope else start
        pos=body.index(old,offset)
        original=dict(items(body))
        edited=dict(items(body[:pos]+new+body[pos+len(old):]))
        different=[k for k in original if original[k]!=edited[k]]
        assert len(different)==1,line
        target=different[0]
        assert not scope or target==scope,line
        test='test_'+key
        used=live([test])
        assert target in used, line
        rename={k:k+'_fault'+str(i) for k in used if target in live([k])}
        replace=re.compile(r'b"(?:\\.|[^"\\])*"|\b\w+\b')
        for k in code:
            if k in rename:
                text=edited[target] if k==target else code[k]
                copies.append(replace.sub(lambda m:rename.get(m[0],m[0]),text))
        shared.update(used-rename.keys())
        cases[rename[test]]=old
    program=[source for k,source in code.items() if k in shared]
    return '\n'.join(program+copies), cases
