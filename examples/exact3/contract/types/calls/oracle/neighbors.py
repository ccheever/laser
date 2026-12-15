"""Verify that the pinned standard and status one-edit sets are disjoint."""
import ast,hashlib

def terms(path,key):
    value=next(s.split("=",1)[1] for s in path.read_text().splitlines() if s.startswith("const "+key+":"))
    words=ast.literal_eval(value).split(b"\0")
    assert words[-1]==b"" and all(words[:-1])
    return words[:-1]

def edits(s):
    for i in range(len(s)+1):
        a,b=s[:i],s[i:]
        if b:yield a+b[1:]
        if len(b)>1:yield a+b[1::-1]+b[2:]
        for c in range(128):
            t=a+bytes([c])
            yield t+b
            if b:yield t+b[1:]

def check(base,group):
    words=terms(base/"lead/shadows.lsrk","CT_STANDARD_NAMES")
    status=terms(group/"names.lsrk","CT_CA_STATUS")
    sets=[]
    for keys in (words,status):
        sets.append({t for key in keys for t in edits(key) if t!=key and 3<=len(t)<=64})
    assert sets[0].isdisjoint(sets[1])
    return {"standard":len(sets[0]),"status":len(sets[1])}
