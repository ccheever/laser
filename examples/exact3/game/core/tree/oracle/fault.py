"""Run a kmutate copy against the original test join and committed answers."""
from pathlib import Path
import os
import re
import subprocess

base=Path(os.environ["TREE_VECTORS"])
source="".join(Path(p).read_text().rstrip()+"\n" for p in Path("join").read_text().splitlines())
full=(base/"before").read_text()+source+(base/"after").read_text()
# Only the transitive callees of tests are necessary. Never replace a
# mutated function with its pre-mutation body.
parts=re.split(r"\n(?=\S)",full)
defs={}
for block in parts:
    m=re.match(r"(?:pub )?(?:fn|record|sum|const) (\w+)",block)
    if m:
        defs[m[1]]=block
used=set()
todo=[n for n in defs if n.startswith("test_gc_tree_")]
while todo:
    name=todo.pop()
    if name not in used:
        used.add(name)
        todo.extend(n for n in re.findall(r"\b\w+\b",defs[name]) if n in defs)
Path("fault.lsrk").write_text("\n".join(b for n,b in defs.items() if n in used)+"\n")
subprocess.run([os.environ["LASER"],"test","fault.lsrk","--target=native64"],check=True)
