"""Standalone mutation tests use only functions reached by that replay.

K calls here are direct. Keep every declaration and every reached function
verbatim, in join order. Compile an unmodified control for each distinct
replay and check its counts before allowing any failure to count.
"""
from pathlib import Path
import re

def isolate(case):
    parts=[]
    functions={}
    for path in Path("join").read_text().splitlines()+["replay"]:
        code=case if path=="replay" else Path(path).read_text()
        starts=list(re.finditer(r"^(?:@export_abi\n)?(?:pub )?(fn|const|record|sum) (\w+)",code,re.M))
        parts.append((path,None,code[:starts[0].start()]))
        for i,m in enumerate(starts):
            body=code[m.start():starts[i+1].start() if i+1<len(starts) else len(code)]
            fn=m[2] if m[1]=="fn" else None
            if fn:
                assert fn not in functions,fn
                functions[fn]=body
            parts.append((path,fn,body))
    roots=[fn for fn in functions if fn.startswith("test_")]
    assert roots
    pending=list(roots)
    seen=set()
    while pending:
        name=pending.pop()
        if name in seen:
            continue
        seen.add(name)
        for call in re.findall(r"\b(\w+)\s*\(",functions[name]):
            if call in functions:
                pending.append(call)
    selected={}
    for path,fn,body in parts:
        if fn is None or fn in seen:
            selected.setdefault(path,[]).append(body)
    return {path:"".join(lines) for path,lines in selected.items()},len(roots)


def assemble(parts,change=None):
    if change is None:
        return "\n".join(parts.values())+"\n"
    entry,label,before,after=change
    file=entry+".lsrk"
    text=parts[file]
    assert text.count(before)==1 and before!=after, (entry,label)
    return "\n".join(text.replace(before,after) if p==file else v for p,v in parts.items())+"\n"
