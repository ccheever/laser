"""Use the lead's order unchanged in the producer integration probe."""
import os, sys
from pathlib import Path

def link_entry(groups,files,out,here):
    """Use the tree producer's portable pair if its session omits them."""
    import re
    reader=groups.read_source
    session="tree/session.lsrk"
    extra=[]
    if session in files:
        for name in ("la_tree_bind_removed","la_tree_take_removed"):
            signature="fn "+name+"("
            if any(signature in reader(path) for path in files if path.startswith("tree/")):
                continue
            portable=reader("tree/portable.lsrk")
            block,=re.findall(r"^fn "+name+r"\([^\n]*\n(?:\t[^\n]*\n)*",portable,re.M)
            extra.append(block)
    def local(path):
        if path.startswith("jobs/"): return (here/path[5:]).read_text()
        if path==session: return reader(path)+"\n"+"\n".join(extra)
        return reader(path)
    # The published journal module and generated Copy closure are both
    # named fields.lsrk. Give the journal its own import path in scratch.
    import tempfile, shutil
    home=Path.cwd()
    sources={p:local(p) for p in files}
    groups.read_source=lambda p:sources[p].replace('from "fields.lsrk" import ', 'from "journal_fields.lsrk" import ')
    try:
        with tempfile.TemporaryDirectory(dir=out) as stage:
            os.chdir(stage)
            try:
                shutil.copytree(home/"shared","shared")
                shutil.copyfile("shared/fields.lsrk","shared/journal_fields.lsrk")
                stats=groups.link(files,out)
            finally:
                os.chdir(home)
        stats["portable_tree_functions"]=[s.split("(")[0][3:] for s in extra]
        return stats
    finally:
        groups.read_source=reader

def joined(api,here):
    # The parent applies its verified unit product at join time. Keep
    # the same source reader, substituting only the local mutation copy.
    old=os.environ["TMPDIR"]
    sys.path.insert(0,str(api/"oracle"))
    try:
        import groups
        files=list(groups.SOURCES)
        for name in groups.assignments():
            if name!="core": files.extend(groups.production(name))
        files.append("oracle/storage/bookmarks.lsrk")
        files.extend(groups.SESSION)
        link_entry(groups,files,Path(old),here)
        return (Path(old)/"combined.lsrk").read_text()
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
