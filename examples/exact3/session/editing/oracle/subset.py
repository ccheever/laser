"""Restrict a fast mutation check to definitions used by its original tests."""
import re

DECL=re.compile(r"^(?:@export_abi\n)?(?:pub )?(?:fn|const|record|sum) (\w+)\b",re.M)
WORD=re.compile(r"\b[A-Za-z_]\w*\b")


def declarations(source):
    matches=list(DECL.finditer(source))
    items={}
    for i,match in enumerate(matches):
        end=matches[i+1].start() if i+1<len(matches) else len(source)
        name=match[1]
        assert name not in items,name
        items[name]=source[match.start():end]
    return items


def subset(source,tests):
    items=declarations(source+"\n"+tests)
    pending=[n for n in items if n.startswith("test_")]
    assert pending
    reached=set()
    while pending:
        name=pending.pop()
        if name in reached:
            continue
        reached.add(name)
        pending.extend((set(WORD.findall(items[name])) & items.keys())-reached)
    body="".join(items[n] for n in items if n in reached)
    tokens=set(WORD.findall(body))
    imports=[]
    if "SesStaged" in tokens:
        tokens.add("SesSourcePath")
    if "SesCandidate" in tokens:
        tokens.add("SesEdit")
    if "ses_refusal_empty" in tokens:
        tokens.update(("SesRefusal","SesRefusalText"))
    # Imported function signatures also need their record layouts,
    # including inferred locals with no explicit type in the caller.
    for path,symbols in re.findall(r'^from "([^"]+)" import (.+)$',source,re.M):
        used=[word.strip() for word in symbols.split(",") if word.strip() in tokens]
        if used:
            imports.append(f'from "{path}" import {", ".join(used)}')
    return "\n".join(imports)+"\n"+body
