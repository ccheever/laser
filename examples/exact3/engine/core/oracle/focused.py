"""Keep reachable declarations unchanged and in their production order."""
import re

def focus(source,roots):
    chunks=re.split(r"(?m)(?=^(?:@export_abi\n)?(?:pub )?(?:fn|record|sum|const) )",source.replace("@export_abi\n",""))
    parts={}
    for chunk in chunks:
        match=re.match(r"^(?:pub )?(?:fn|record|sum|const) (\w+)",chunk)
        if match:
            name=match[1]
            assert name not in parts
            parts[name]=chunk
    needed=set()
    todo=list(roots)
    while todo:
        key=todo.pop()
        if key in needed: continue
        needed.add(key)
        code=re.sub(r'//[^\n]*|b"(?:[^"\\]|\\.)*"',"",parts[key])
        todo.extend(k for k in re.findall(r"\b\w+\b",code) if k in parts and k not in needed)
    return "".join(text for k,text in parts.items() if k in needed)
