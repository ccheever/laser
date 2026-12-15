"""Use the lead's order unchanged in the producer integration probe."""
import os, sys
from pathlib import Path

def joined(api,here):
    # The parent applies its verified unit product at join time. Keep
    # the same source reader, substituting only the local mutation copy.
    old=os.environ["TMPDIR"]
    sys.path.insert(0,str(api/"oracle"))
    try:
        from groups import assignments, production, SOURCES, SESSION, read_source
        parts=[read_source(name) for name in SOURCES]
        for name in assignments():
            if name=="jobs":
                parts.extend((here/p).read_text() for p in (here/"SOURCES").read_text().split())
            elif name!="core":
                parts.extend(read_source(p) for p in production(name))
        parts.extend(read_source(name) for name in SESSION)
        return "\n".join(parts)
    finally:
        os.chdir(here)
        os.environ["TMPDIR"]=old
        sys.path.pop(0)

def reachable(src):
    """Keep the declaration closure of these tests for disposable mutation builds."""
    import re
    blocks=re.split(r"(?m)(?=^(?:@|(?:pub )?(?:fn|record|sum|slab|const|owner) ))",src)
    decl={}
    for block in blocks:
        m=re.match(r"(?:pub )?(?:fn|record|sum|slab|const|owner) +(\w+)",block)
        if m: decl[m[1]]=block
    pending=[n for n in decl if n.startswith("test_la_jobs_")]
    used=set()
    while pending:
        name=pending.pop()
        if name in used: continue
        used.add(name)
        pending.extend(n for n in re.findall(r"\b\w+\b",decl[name]) if n in decl and n not in used)
    return "\n".join(v for k,v in decl.items() if k in used)
