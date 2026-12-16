"""Use the lead's order unchanged in the producer integration probe."""
import os, sys
from pathlib import Path

def link_entry(groups, out, here):
    """Link the lead's owner variants, then clients of generated exchange."""
    files=list(groups.SOURCES)
    for name in groups.assignments():
        if name=="core": continue
        entries=groups.production(name,with_owners=True)
        if name=="txn":
            live=next(i for i,path in enumerate(entries) if path.startswith("txn/live/"))
            entries[live:live]=groups.shared_services()
        files.extend(entries)
    files.append("oracle/storage/bookmarks.lsrk")
    files.extend(groups.SESSION)
    assert len(files)==len(set(files))
    reader=groups.read_source
    def local(path):
        if path.startswith("jobs/"): return (here/path[5:]).read_text()
        return reader(path)
    groups.read_source=local
    try:
        stats=groups.link(files,out)
    finally:
        groups.read_source=reader
    return files,stats

def joined(api,here):
    old=os.environ["TMPDIR"]
    sys.path.insert(0,str(api/"oracle"))
    try:
        import groups
        link_entry(groups,Path(old),here)
        return (Path(old)/"combined.lsrk").read_text()
    finally:
        os.chdir(here)
        os.environ["TMPDIR"]=old
        sys.path.pop(0)

def reachable(src,roots=None):
    """Keep the declaration closure of these tests for disposable mutation builds."""
    import re
    blocks=re.split(r"(?m)(?=^(?:@|(?:pub )?(?:fn|record|sum|slab|const|owner) ))",src)
    decl={}
    for block in blocks:
        m=re.match(r"(?:pub )?(?:fn|record|sum|slab|const|owner) +(\w+)",block)
        if m: decl[m[1]]=block
    pending=list(roots) if roots is not None else [n for n in decl if n.startswith("test_la_jobs_")]
    used=set()
    while pending:
        name=pending.pop()
        if name in used: continue
        used.add(name)
        pending.extend(n for n in re.findall(r"\b\w+\b",decl[name]) if n in decl and n not in used)
    return "\n".join(v for k,v in decl.items() if k in used)


def focused(suite, file):
    """Keep only fixed tests reaching this file and their declaration closure."""
    import re
    targets=set(re.findall(r"^(?:pub )?(?:fn|const|record|sum|slab|owner) (\w+)",Path(file).read_text(),re.M))
    # Attribute reachability separately for each root, including helpers.
    roots=re.findall(r"^pub fn (test_la_jobs_\w+)\(",suite,re.M)
    decl=reachable(suite)
    # Use the same parser as the reachability check for each test.
    keep=[name for name in roots if targets.intersection(re.findall(r"\b\w+\b",reachable(decl,[name])))]
    assert keep,file
    body=reachable(decl,keep)
    words=set(re.findall(r"\b\w+\b",body))
    headers=[]
    for module,names in re.findall(r'^from "(\w+\.lsrk)" import (.+)$',suite,re.M):
        used=[n for n in names.split(", ") if n in words]
        if used and module!="exchange.lsrk":
            # A call may infer an imported record without naming it.
            used=[n for n in names.split(", ") if n in words or n[0].isupper()]
        if used: headers.append(f'from "{module}" import {", ".join(used)}')
    return "\n".join(headers+[body])
