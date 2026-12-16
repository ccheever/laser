"""Join transaction operations while preserving the published module boundaries."""
from pathlib import Path
import hashlib, re, shutil

def paths():
    return [Path(folder)/name for folder in ("owners","live")
            for name in Path(folder,"SOURCES").read_text().split()]

def imports(text):
    return re.findall(r'^from "(\w+\.lsrk)" import (.+)$',text,re.M)

def body(text):
    return re.sub(r'^from ".+?" import .+\n','',text,flags=re.M)

def qualify_walkers(text):
    # The flat tree and its callers use the original read-only restore
    # loan. The added tree journal declares a different mutable loan.
    for verb in ("restore","orphan"):
        text=text.replace("la_simple_tree_"+verb+"_children(", "la_txn_old_"+verb+"_children(")
    return text

def transaction_body(text):
    return qualify_walkers(body(text))

def stage(work,shared,text):
    # Stage unmodified siblings, including transitive dependencies.
    todo=[file for file,_ in imports(text)]
    modules={}
    while todo:
        file=todo.pop()
        if file in modules: continue
        # exchange is emitted by the lead's record splitter in the
        # initial join and copied from that join for focused replays.
        path=shared/file
        if file=="exchange.lsrk" and not path.exists(): path=work/file
        if path!=work/file: shutil.copyfile(path,work/file)
        modules[file]=hashlib.sha256(path.read_bytes()).hexdigest()
        todo.extend(f for f,_ in imports(path.read_text()))
    return modules

def header(text):
    names={}
    for file,items in imports(text):
        names.setdefault(file,set()).update(items.split(", "))
    return "".join(f'from "{file}" import {", ".join(sorted(items))}\n' for file,items in names.items())

def join(base,sources):
    text="\n".join([base,*[p.read_text() for p in sources]])
    return header(text)+body(text)

def focused(replay,source,work,shared):
    # A small mutation join needs the transitive fields of records in
    # signatures too. Let the compiler diagnose any incomplete imports.
    modules=stage(work,shared,replay)
    records={}
    for file in modules:
        text=(work/file).read_text()
        for name,fields in re.findall(r"(?m)^pub record (\w+):\n((?:\t.*\n)+)",text):
            records[name]=set(re.findall(r"\w+",fields))
        # K infers local types from imported function results. Import
        # the signature's argument and result records even when the
        # caller does not spell the types (e.g. la_slot_key).
        for name,signature in re.findall(r"(?m)^pub fn (\w+)(.*)$",text):
            records[name]=set(re.findall(r"\w+",signature))
    used=set(re.findall(r"\w+",source))
    while True:
        before=len(used)
        for name in records.keys() & used: used.update(records[name])
        if before==len(used): break
    lines=[]
    for file,items in imports(replay):
        names=sorted(set(items.split(", ")) & used)
        if names: lines.append(f'from "{file}" import {", ".join(names)}')
    return "\n".join([*lines,source])

def check_names(path):
    # Check the caller's scope. For example lists has a private
    # la_child_empty and frames exports its own unrelated constructor.
    text=re.sub(r"//[^\n]*","",path.read_text())
    names=re.findall(r"^(?:pub )?(?:fn|const|record|slab|sum|owner) +(\w+)",text,re.M)
    for file,items in imports(text):
        public=set(re.findall(r"^pub (?:fn|record) +(\w+)",(path.parent/file).read_text(),re.M))
        direct=items.split(", ")
        assert set(direct)<=public,(file,set(direct)-public)
        names.extend(direct)
    assert len(set(names))==len(names), "duplicate declaration or import"
    calls=set(re.findall(r"\b((?:la_|lu_|base_|La[A-Z])\w*)\(",text))
    assert not calls-set(names),sorted(calls-set(names))
    return len(names)
