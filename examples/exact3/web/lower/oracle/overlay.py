from pathlib import Path
import os, shutil

def prepare(work,rust):
    tree=work/'reference'
    if not tree.exists():
        shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    src=tree/'web/src'
    for p in (rust/'web/src').glob('*.rs'):
        dst=src/p.name
        if p.read_bytes()!=dst.read_bytes():
            shutil.copy2(p,dst)
    visit=src/'visit_writes.rs'
    visit.write_text(visit.read_text()+'\n#[cfg(test)] pub(crate) fn oracle_autofill(s:&str)->bool{autofill(s,false)}\n')
    expr=src/'expr.rs'
    expr.write_text(expr.read_text()+'\n#[cfg(test)]\nmod lower_oracle;\n')
    (src/'expr').mkdir(exist_ok=True)
    shutil.copyfile('oracle/harvest.rs',src/'expr/lower_oracle.rs')
    shutil.copyfile("oracle/more.rs",src/"expr/more.rs")
    shutil.copyfile("oracle/bodies.rs",src/"expr/bodies.rs")
    shutil.copyfile("oracle/extra.rs",src/"expr/extra.rs")
    return tree
