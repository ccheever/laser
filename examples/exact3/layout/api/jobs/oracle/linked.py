"""Use the lead's order unchanged in the producer integration probe."""
import ast
from pathlib import Path

def joined(api,here):
    tree=ast.parse((api/"oracle/run.py").read_text())
    core=next(ast.literal_eval(s.value) for s in tree.body if isinstance(s,ast.Assign)
              and getattr(s.targets[0],"id",None)=="SOURCES")
    paths=[api/p for p in core]
    for line in (api/"GROUPS.tsv").read_text().splitlines()[1:]:
        name=line.split("\t")[0]
        if name=="jobs":
            paths.extend(here/p for p in (here/"SOURCES").read_text().splitlines())
            continue
        if name=="core": continue
        manifest=api/name/"SOURCES"
        if manifest.exists():
            paths.extend(manifest.parent/p for p in manifest.read_text().splitlines() if p and not p.startswith("#"))
    groups=ast.parse((api/"oracle/groups.py").read_text())
    session=next(ast.literal_eval(s.value) for s in groups.body if isinstance(s,ast.Assign)
                 and getattr(s.targets[0],"id",None)=="SESSION")
    paths.extend(api/name for name in session)
    return "\n".join(p.read_text() for p in paths)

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
