"""Stage the transitive K import graph next to a generated entry module."""
import hashlib
from pathlib import Path
import re
import shutil

IMPORT=r'^from "([a-zA-Z0-9_]+\.lsrk)" import .+$'

def graph(src):
    paths={}
    def visit(code):
        for name in re.findall(IMPORT,code,re.M):
            if name in paths: continue
            p=Path('types.lsrk') if name=='types.lsrk' else Path('shared')/name
            paths[name]=p
            visit(p.read_text())
    visit(src)
    return paths

def stage(src,work):
    key=hashlib.sha256()
    paths=graph(src)
    for name,p in sorted(paths.items()):
        shutil.copyfile(p,work/name)
        key.update(p.read_bytes())
    key.update(src.encode())
    return key.hexdigest(),list(map(str,paths.values()))
